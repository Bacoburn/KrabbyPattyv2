"""Translate and boot-test the default xv6 x86 kernel one routine at a time."""

import argparse
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import sys
import tempfile

from translator import (
    ModelOutputError, ModelTimeoutError, TranslationError, positive,
    request_translation, run, translation_plan,
)

from .qemu import SmokeFailure, find_qemu, smoke

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parent / "original_xv6_86"
OUTPUT = HERE.parent / "generated"
TARGET = "i586-unknown-linux-gnu"
GUEST_CFLAGS = "-march=i586"
DISK_IMAGES = ("xv6.img", "fs.img")
STEPS = {
    "namecmp": """Provide pub fn namecmp(left: &[u8; 14], right: &[u8; 14]) -> i32.
Match xv6 strncmp exactly for up to 14 unsigned bytes. At the first difference,
return i32::from(left_byte) - i32::from(right_byte), even when one byte is zero.
An equal NUL pair ends the comparison with zero. Equal full-width names also
return zero. Bytes after an equal NUL pair are irrelevant.""",
    "skipelem": """Provide pub fn skipelem(path: &[u8], name: &mut [u8; 14]) -> Option<usize>.
path contains a terminating NUL. Skip leading slashes, then return None
without changing name if the next byte is NUL. Otherwise copy up to 14 bytes
of the first path component. For fewer than 14 bytes, write one NUL after the
copied bytes and leave the rest of name as it was. Skip slashes after the
component and return its successor's byte offset, including the offset of the
terminating NUL when the component was last. Stop at the first NUL.""",
    "dirlookup": """Provide pub fn dirlookup<F>(size: u32, name: &[u8; 14], read_entry: F)
    -> Result<Option<(u32, u16)>, ()>
where F: FnMut(u32) -> Option<(u16, [u8; 14])>.
Scan the already-locked directory at byte offsets 0, 16, 32, ... below size.
Each call to read_entry returns the inode number and name or None on a short
read. Return Err(()) immediately on a short read. Skip zero inode numbers.
Use namecmp(name, &entry_name), which the harness puts in scope. Return the
first matching offset and inode pair, or Ok(None) when there is no match.
The C adapter retains locking assumptions, panic, the optional output
pointer, and the final iget. Do not implement those in the Rust function.""",
    "namex": """Provide pub fn namex(
    path: &[u8], want_parent: bool,
    next_component: impl FnMut(&[u8]) -> Option<(usize, [u8; 14])>,
    visit: impl FnMut([u8; 14], bool) -> bool,
) -> bool.
The C adapter already holds the root inode for an absolute path or the
current directory for a relative path. Start with the entire NUL-terminated
path, including its leading slashes. Call next_component on the remaining
slice. When it returns Some((offset, name)), offset is relative to that slice
and points to the next component or the terminating NUL. The callback also
updates the caller's name buffer, preserving skipelem's truncation, NUL,
and untouched trailing bytes. Use the returned name as-is.
Call visit(name, stop_at_parent) once per component, where stop_at_parent is
true exactly when want_parent is true and the byte at offset is NUL. In
regular mode visit looks up the component in the current directory and moves
to the child inode. In stop-at-parent mode it only checks that the current
inode is a directory. If visit returns false, return false immediately. If
stop_at_parent is true and visit succeeded, return true immediately without
looking up the final component. Otherwise continue with the slice at offset.
On None from next_component, return true for normal lookup and false for
parent lookup. This includes paths containing only slashes or no bytes before
NUL. Let the C adapter handle all inode references, locks, and cleanup.
Do not parse the path yourself or invoke callbacks outside this sequence.""",
    "dirlink": """Provide pub fn dirlink(
    size: u32, name: &[u8; 14], inum: u32, already_exists: bool,
    read_inum: impl FnMut(u32) -> Option<u16>,
) -> Result<Option<(u32, [u8; 16])>, ()>.
The C adapter has already looked up the name under the directory lock.
If already_exists is true, return Ok(None) without calling read_inum.
Otherwise scan offsets 0, 16, 32, ... below size. read_inum returns the
inode number for a complete record or None on a short read. Return Err(())
on the first short read. An inode number of zero marks a free slot. Stop
at the first free slot. If all slots are occupied or the directory is empty,
use size as the append offset. Directory sizes are multiples of 16.
Return Ok(Some((offset, entry))) for either insertion. Encode the low
16 bits of inum as the first two bytes of entry in little-endian order.
Copy all 14 bytes of name into the remaining bytes. The adapter has already
zero-padded short names as strncpy does, and full-width names have no extra
terminator. The C adapter retains inode locks, reference handling, the
transaction, writei, and the original panic messages.""",
    "isdirempty": """Provide pub fn isdirempty(
    size: u32, read_inum: impl FnMut(u32) -> Option<u16>,
) -> Result<bool, ()>.
The C caller holds the directory inode lock. Skip the two 16-byte entries
for '.' and '..' by starting at byte offset 32. Visit offsets 32, 48, 64,
and so on strictly below size, in order. The callback returns the inode
number for a complete entry or None when the read was short. Return Err(())
on the first short read. A zero inode number denotes an unused slot. Return
Ok(false) immediately for a nonzero inode number. Return Ok(true) if every
visited slot is unused, including when size is no greater than 32. Do not
read any more slots after a live entry or a read error. The C adapter
retains readi and panics with the original message on a read error.""",
    "sys_unlink": """Provide pub fn sys_unlink<T>(
    name: &[u8; 14],
    lookup: impl FnOnce() -> Option<(T, i16, bool)>,
    is_empty: impl FnOnce(&T) -> bool,
) -> Result<T, UnlinkError>.
UnlinkError is in scope with variants Rejected and BadLinkCount. C resolves
and locks the parent before calling this function. name is its final byte
component, zero-padded for short names. Reject exactly '.' and '..' with
Err(UnlinkError::Rejected) before calling lookup. A leading dot is otherwise
valid. lookup returns None for a missing entry or Some((target, nlink,
is_directory)) for the locked target. Reject a missing entry. If nlink is
less than one, return Err(UnlinkError::BadLinkCount) before any emptiness
check. For a directory, call is_empty(&target) and reject if it is false.
For other inode types, do not call is_empty. Return Ok(target) to authorize
removal. C then clears the entry, updates link counts, and releases locks
and references in the original order. C also handles the transaction,
syscall arguments, and the original panic messages.""",
    "sys_link": """Provide pub fn sys_link<T>(
    is_directory: bool, reserve: impl FnOnce() -> T,
    insert: impl FnOnce(&T) -> bool, rollback: impl FnOnce(T),
) -> bool.
C has resolved and locked the source inode in the active transaction.
Return false for a directory without calling any callback. Otherwise call
reserve first. It increments and persists the source inode's link count
while locked, then unlocks it and returns an opaque token. Call insert
once with a reference to that token. It resolves and locks the destination
parent, checks the device, attempts dirlink, and releases that parent.
Return true on insertion success without rollback. On insertion failure,
call rollback with the token exactly once before returning false. Rollback
takes the source lock again, decrements and persists its count, and unlocks
it. C retains syscall argument handling, transactions, and reference
cleanup. Preserve this order so the source link count covers the new entry
before it can become visible.""",
    "create": """Provide pub fn create<T>(
    kind: i16, existing: Option<(T, i16)>,
    allocate: impl FnOnce() -> T, init_directory: impl FnOnce(&T),
    install: impl FnOnce(&T),
) -> Option<T>.
The xv6 inode types are T_DIR=1, T_FILE=2, and T_DEV=3. If there is an
existing locked inode, return its token only when both kind and its type
are T_FILE. Otherwise return None. Do not call callbacks for an existing
inode. On a miss the parent is still locked. Call allocate once to get a
new locked inode with major, minor, and nlink initialized. Only for T_DIR,
call init_directory on that token to update the parent's link count and
create '.' and '..'. Then call install once to publish the new name in
the parent. Return the new token. The C adapter resolves the parent and
existing name, owns the locks and references, and implements all inode and
directory operations, including the original panic behavior.""",
    "sys_open": """Provide pub fn sys_open<T, F>(
    mode: i32, acquire: impl FnOnce(bool) -> Option<(T, bool)>,
    allocate_fd: impl FnOnce(T) -> Option<F>,
) -> Option<(F, bool, bool)>.
The xv6 flags are O_RDONLY=0, O_WRONLY=1, O_RDWR=2, and O_CREATE=0x200.
Call acquire once with whether O_CREATE is set. It either creates/reuses
a regular file, or resolves and locks an existing inode. Return None if
acquisition fails. The second returned value says whether the inode is a
directory. In the non-creation branch reject a directory unless mode is
exactly O_RDONLY. Do not allocate a descriptor for a rejected inode.
Call allocate_fd with the acquired token and return None on failure.
On success return the descriptor token, readable = (mode & O_WRONLY) == 0,
and writable = (mode & (O_WRONLY | O_RDWR)) != 0, in that order. Preserve
these bit tests even for mixed or unknown flags. C handles the filesystem
transaction, lock release, rollback of partial allocation, and file
descriptor initialization.""",
    "fileread": """Provide both public functions:
pub fn fileread(
    readable: bool, kind: i32, read_pipe: impl FnOnce() -> i32,
    read_inode: impl FnOnce() -> i32,
) -> Result<i32, ()>;
pub fn advance_file_offset(offset: u32, result: i32) -> u32;
If readable is false, return Ok(-1) without calling either callback,
regardless of kind. FD_PIPE=1 and FD_INODE=2. Dispatch to the matching
callback exactly once and return its signed result unchanged in Ok. An
unsupported kind on a readable file returns Err(()), which the adapter
maps to the original panic. The callbacks capture the buffer and count.
The inode callback holds the inode lock during the I/O and invokes
advance_file_offset under that lock. For a strictly positive result, add
its unsigned value to the u32 offset with wrapping, matching C unsigned
arithmetic. For zero and negative results, return the original offset.""",
    "filewrite": """Provide pub fn filewrite(
    writable: bool, kind: i32, count: i32, max_chunk: i32,
    write_pipe: impl FnOnce() -> i32,
    write_chunk: impl FnMut(i32, i32) -> i32,
) -> Result<i32, WriteError>.
The harness already defines and imports WriteError. Use
WriteError::InvalidFile and WriteError::ShortWrite directly. Do not
declare or import WriteError in the generated module.
1. If writable is false, return Ok(-1) without calling either callback.
   For FD_PIPE=1, return Ok(write_pipe()). An inode has FD_INODE=2.
   For any other writable kind, return Err(WriteError::InvalidFile).
2. For an inode, initialize completed = 0. While completed < count,
   set requested = (count - completed).min(max_chunk) and call exactly
   write_chunk(completed, requested). The first argument is the byte
   offset within the input buffer. The second is the number of bytes to
   write. For count=10 and max_chunk=4, successful calls have arguments
   (0, 4), (4, 4), and (8, 2). max_chunk is the positive log limit.
3. If the callback returns a negative result, return Ok(-1) immediately,
   including after a successful earlier chunk. If the result is zero or
   positive and differs from requested, return Err(WriteError::ShortWrite).
   Otherwise add the result to completed and continue the loop.
4. After the loop, return Ok(count) if completed == count or Ok(-1)
   otherwise. Zero and negative counts make no inode callback calls.
The adapter owns the buffer and advances the inode's shared offset under
its lock inside each log transaction. Do not roll back earlier writes.""",
    "readi": """Provide both public functions:
pub fn readi(
    size: u32, offset: u32, count: u32, block_size: u32,
    transfer: impl FnMut(u32, u32),
) -> i32;
pub fn transfer_inode_blocks(
    offset: u32, count: u32, block_size: u32, transfer: impl FnMut(u32, u32),
);
The C caller holds the inode lock and handles device I/O separately.
Return -1 if offset > size or if offset + count overflows u32. Use
checked_add before clipping. Clamp a valid read count to size - offset,
pass it to transfer_inode_blocks, and return the clamped count as i32.
transfer_inode_blocks receives an already validated, non-overflowing range
and a positive block_size. Start with copied = 0. While copied < count,
the current file position is offset + copied. Set length to the smaller
of count - copied and block_size - ((offset + copied) % block_size).
Call exactly transfer(copied, length), with the zero-based offset in the
caller's buffer first and the byte count second. Then add length to copied.
For offset=6, count=7, and block_size=4, call (0, 2), (2, 4), and (6, 1).
A zero count makes no callback calls. The callback handles block mapping,
buffer-cache access, and copying.""",
    "writei": """Provide pub fn writei(
    size: u32, offset: u32, count: u32, block_size: u32, max_size: u32,
    transfer: impl FnMut(u32, u32), grow: impl FnOnce(u32),
) -> i32.
The C caller holds the inode lock, maintains the transaction, and handles
device I/O separately. Return -1 without callbacks if offset > size,
offset + count overflows u32, or the resulting end exceeds max_size. A
valid zero count returns 0 without callbacks. For a valid nonempty write,
call exactly transfer_inode_blocks(offset, count, block_size, transfer).
The harness supplies this helper in scope. Pass the transfer callback to
it unchanged. The helper calls transfer(buffer_offset, length), with the
buffer offset first, in increasing order within block boundaries. Do not
declare or import the helper or call transfer yourself. For offset 6,
count 7, and block size 4, the calls are (0, 2), (2, 4), and (6, 1).
After all transfers finish, call grow(end)
exactly once if end exceeds the original size. Do not call grow for an
overwrite. Return count as i32 on success. The C callbacks handle mapping,
copying, updating the inode size, and logging the changed blocks.""",
    "bmap": """Provide both public functions:
pub fn bmap<T>(
    logical: u32, direct_count: u32, indirect_count: u32,
    direct: impl FnOnce(u32) -> T, indirect: impl FnOnce(u32) -> T,
) -> Option<T>;
pub fn bmap_slot(current: u32, allocate: impl FnOnce() -> u32) -> u32;
If logical < direct_count, call direct(logical) once and return its
opaque result in Some. Otherwise compute index = logical - direct_count.
If index < indirect_count, call indirect(index) once and return its
opaque result in Some. Return None without callbacks on an out-of-range
logical block. Do not add the two counts or subtract before the direct
check. With xv6's 12 direct and 128 indirect slots, logical 11 selects
direct(11), 12 selects indirect(0), and 139 selects indirect(127).
Separately, bmap_slot returns the existing address unchanged if current
is nonzero, without calling allocate. For zero, call allocate exactly
once and return the new address. C holds the inode lock and handles the
actual slot writes, disk allocation, indirect buffer lifetime, and logging.
It maps None to the original out-of-range panic.""",
    "itrunc": """Provide both public functions:
pub fn itrunc(
    direct: &[u32], has_indirect: bool, release_direct: impl FnMut(u32),
    release_indirect: impl FnOnce(),
);
pub fn itrunc_indirect(entries: &[u32], release_entry: impl FnMut(u32));
Visit the direct slots from index zero upward. For each nonzero address,
call release_direct with its zero-based slot index, not its address.
After every direct slot has been visited, call release_indirect exactly
once if has_indirect is true. It opens the table, invokes itrunc_indirect,
releases the buffer, then frees and clears the table pointer. In
itrunc_indirect visit the entries in order and call release_entry with
the zero-based index of each nonzero address. Skip all zero entries. C
holds the inode lock and transaction, clears released direct slots, and
sets and persists size zero after itrunc returns.""",
    "bfree": """Provide pub fn bfree(bitmap_byte: u8, bit: u32) -> Option<u8>.
Bit zero is the least-significant bit. For bit >= 8 return None. For a
valid bit, return None if it is already clear. Otherwise return Some of
the byte with only that bit cleared, preserving the seven other bits.
C reads the appropriate byte from a locked bitmap block, maps None to
the original freeing-free-block panic, and logs a successful update.""",
    "balloc": """Provide both public functions:
pub fn balloc<T>(
    total: u32, bits_per_page: u32,
    try_page: impl FnMut(u32, u32) -> Option<T>,
) -> Option<T>;
pub fn balloc_find(bitmap: &[u8], valid_bits: u32) -> Option<u32>;
bits_per_page is positive. Visit each bitmap block in increasing order
starting at base 0. At each base < total, set valid = min(bits_per_page,
total - base), call exactly try_page(base, valid), and return its opaque
token immediately on Some. On None advance base by valid. For total 22
and capacity 8, a full scan calls (0, 8), (8, 8), then (16, 6).
Return None on exhaustion, including total zero. In balloc_find scan bit
indices 0 through valid_bits-1, low bit first in each byte. Return the
first clear bit's index or None if all valid bits are set. If valid_bits
exceeds the slice's capacity, return None. Ignore padding past valid_bits.
C holds the bitmap buffer lock while finding and marking the bit, logs the
update, releases that buffer, and zeros the allocated block before return.
The adapter maps allocator exhaustion to the original panic.""",
    "ialloc": """Provide both public functions:
pub fn ialloc<T>(ninodes: u32, try_inode: impl FnMut(u32) -> Option<T>) -> Option<T>;
pub fn initialize_inode(current_type: i16, kind: i16) -> Option<[u8; 64]>;
In ialloc, visit the inode numbers 1 through ninodes-1 in increasing
order. Inode zero is reserved. Call try_inode once per number and return
its opaque token immediately on Some. Return None on exhaustion, including
ninodes zero or one. C translates None to the original panic.
In initialize_inode, return None for a nonzero current_type. For
current_type zero, return a fresh 64-byte record initialized to zero,
with kind stored in bytes 0 and 1 as a little-endian i16. The other 62
bytes remain zero, regardless of data previously in the free record.
C holds the disk buffer lock while checking the type and writing the
record, logs the reservation, releases the buffer, and calls iget.
The result represents an unlocked but referenced inode.""",
    "iupdate": """Provide pub fn iupdate(
    kind: i16, major: i16, minor: i16, nlink: i16, size: u32,
    addresses: &[u32; 13],
) -> [u8; 64].
Encode the exact xv6 x86 on-disk inode layout in little-endian order.
The four signed 16-bit fields kind, major, minor, and nlink begin at
byte offsets 0, 2, 4, and 6 respectively. Preserve their bit patterns.
The unsigned 32-bit size begins at offset 8. Then encode all 13
unsigned 32-bit addresses in order, starting at offset 12. This includes
the indirect table pointer at index 12, offset 60. Do not pad, omit, or
reinterpret any fields. C holds the inode and buffer locks, copies the
result to the correct disk inode, logs the buffer, and releases it.""",
    "ilock": """Provide both public functions:
pub fn ilock<T>(valid: bool, reload: impl FnOnce() -> T) -> Option<T>;
pub fn decode_inode(record: &[u8; 64]) -> (i16, i16, i16, i16, u32, [u32; 13]);
C has already validated the reference and acquired the inode sleep lock.
Return None if valid is true, without calling reload. Otherwise call
reload once and return its opaque result in Some. C holds the lock on
return and handles reading and releasing the disk buffer.
decode_inode reads the four little-endian i16 fields type, major, minor,
and nlink at offsets 0, 2, 4, and 6. Size is a little-endian u32 at
offset 8. Read all 13 little-endian u32 addresses in order from offset
12, including the indirect pointer at offset 60. Return the fields in
that exact order. Preserve signed values and decode a zero type as zero.
C writes the decoded fields to the cached inode, marks it valid, and
handles the original zero-type panic.""",
    "iget": """Provide pub fn iget(
    dev: u32, inum: u32, capacity: u32,
    inspect: impl FnMut(u32) -> (i32, u32, u32),
) -> Option<(u32, bool)>.
The C caller holds the inode cache spin lock. Visit slot indices
0 through capacity-1 in increasing order. inspect(index) returns exactly
(ref_count, cached_dev, cached_inum). If ref_count > 0 and both identifiers
match, return Some((index, true)) immediately, even if an empty slot was
seen earlier. Remember the first index with ref_count == 0. Do not treat
a slot with a negative count or a stale identity in an empty slot as
a live hit. After the full scan, return Some((first_empty, false)) if
available, otherwise None. Zero capacity makes no inspect calls.
C increments a hit's reference count, or initializes the recycled slot
with the new identifiers, one reference, and validity cleared. C handles
locking, exhaustion panic, and returning the referenced unlocked inode.""",
    "idup": """Provide pub fn idup(ref_count: i32) -> i32.
Return ref_count + 1. The input is the positive count of a live inode
and the increment fits i32. C holds the inode cache spin lock when it
reads and updates the count, and returns the original inode reference.
This stage does not allocate, reload, or otherwise modify the inode.""",
    "iput": """Provide both public functions:
pub fn iput(
    valid: bool, nlink: i16, references: impl FnOnce() -> i32,
    reclaim: impl FnOnce(),
);
pub fn release_inode_ref(ref_count: i32) -> i32;
C holds the inode sleep lock when it calls iput. If valid is false or
nlink is nonzero, return immediately without calling either callback.
Otherwise call references exactly once to take a snapshot of the live
reference count under the cache spin lock. Call reclaim exactly once
only if that snapshot is 1. C reclaims blocks and invalidates the disk
and cached inode in that callback, inside the original transaction.
After iput returns, C releases the sleep lock and takes the cache spin
lock again before calling release_inode_ref with the current count.
Return ref_count - 1, allowing a last reference to become zero. Use the
count supplied to that function, which can differ from the earlier
snapshot. C applies the decrement even when no reclamation took place.""",
    "bget": """Provide pub fn bget<T>(
    dev: u32, blockno: u32,
    most_recent_first: impl Iterator<Item = (T, u32, u32)>,
    least_recent_first: impl Iterator<Item = (T, u32, bool)>,
) -> Option<(T, bool)>.
T is an opaque buffer token. Return the selected token as provided by
the iterator. The harness supports Clone + Eq on T for pointer identity.
The C caller holds the buffer cache spin lock. First scan most_recent_first.
Its tuple is (buffer_token, cached_dev, cached_blockno). Return the first
exact device-and-block hit as Some((buffer_token, true)). Do not consume
the other iterator on a hit. If no entry hits, scan least_recent_first.
Its tuple is (buffer_token, ref_count, dirty). Select the first entry with
zero references and dirty == false. Return Some((buffer_token, false)),
or None if no such entry exists. A dirty buffer remains unavailable even
if its reference count is zero. C updates the selected slot under the
spin lock and releases that lock before acquiring the buffer sleep lock.
C maps None to the original exhaustion panic.""",
    "brelse": """Provide pub fn brelse(ref_count: u32) -> (u32, bool).
Return the decremented count and whether to move the buffer to the most
recently used end of the list. Use ref_count.wrapping_sub(1), matching C
unsigned arithmetic. The second result is true exactly when the new
count is zero. C has already released the buffer sleep lock and taken
the cache spin lock. C stores the returned count and performs the linked
list move while holding the spin lock when the boolean is true.""",
    "bread": """Provide pub fn bread(flags: i32, transfer: impl FnOnce()).
C has already obtained a buffer and acquired its sleep lock. Use
B_VALID=0x2. If (flags & 0x2) == 0, call transfer exactly once. If that
bit is set, return without calling transfer, regardless of other flags.
C and the IDE driver own the buffer, flags, and actual disk transfer.
The driver chooses the operation from the buffer flags. Do not change
those flags in this function.""",
    "bwrite": """Provide pub fn bwrite(
    locked: bool, flags: i32, submit: impl FnOnce(i32),
) -> Result<(), ()>.
Return Err(()) without calling submit if locked is false. The C adapter
maps that result to the original bwrite panic. With the sleep lock held,
call submit(flags | 0x4) exactly once to set B_DIRTY, preserving every
other bit. Do this even if B_DIRTY was already set, then return Ok(()).
For example, a valid buffer with flags 0x2 passes 0x6 to submit. C stores
the resulting flags and invokes IDE synchronously while holding the lock.""",
    "read_head": """Provide pub fn read_head(
    header: &[u8; 124], blocks: &mut [i32; 30],
) -> Option<usize>.
Read the signed little-endian i32 count from bytes 0..4. Return None
without changing blocks if that count is negative or larger than 30.
For each index from 0 up to but excluding count, decode the signed
little-endian i32 at bytes (4 + 4*index)..(8 + 4*index) and store it in
blocks[index]. Return Some(count as usize). Leave unused output slots
unchanged, including all slots for an empty header. C validates the
count against the actual log capacity, owns the locked disk buffer, and
does the reads and releases. The generated function only decodes bytes.""",
    "write_head": """Provide pub fn write_head(
    header: &mut [u8; 124], blocks: &[i32; 30], count: usize,
) -> bool.
Return false without modifying header if count is larger than 30. For
a valid count, write count as a little-endian i32 in bytes 0..4. Encode
each of the first count signed i32 block numbers in order, using
little-endian bytes beginning at offset 4 + 4*index. Return true. Leave
all remaining bytes exactly as they were. A count of zero clears just
the count word. C holds the log buffer, validates the physical log
capacity, and synchronously writes the header to disk before releasing it.""",
    "write_log": """Provide pub fn write_log(
    log_start: i32, home_blocks: &[i32], copy: impl FnMut(i32, i32),
).
The slice contains only the active transaction block numbers in header
order. For each index, from zero upward, compute the journal block as
log_start + 1 + index as i32. The first block is reserved for the header.
Call copy(home_blocks[index], journal_block) once per entry. The callback
always takes (source_block, destination_block). For start 10 and home
blocks [40, 7, 33], the exact calls are (40, 11), (7, 12), (33, 13).
Do not call copy for an empty slice. Valid caller addresses fit i32.
C reads the journal buffer before the home buffer, copies the full block
to the journal, writes it, and releases both buffers. This function only
schedules the copies. C owns the transaction and commit marker.""",
    "install_trans": """Provide pub fn install_trans(
    log_start: i32, home_blocks: &[i32], copy: impl FnMut(i32, i32),
).
The slice contains only the committed block numbers in header order.
For each index, from zero upward, compute the journal block as
log_start + 1 + index as i32. Call copy(journal_block, home_blocks[index])
once per entry. The callback always takes (source_block, destination_block).
For start 10 and home blocks [40, 7, 33], the exact calls are (11, 40),
(12, 7), (13, 33). Skip the header and do not call copy for an empty slice.
Valid caller addresses fit i32. C reads both buffers, writes the home
block, and releases the buffers. It clears the commit marker separately
after all copies finish. Implement only the ordered replay loop.""",
    "log_write": """Provide pub fn log_write(
    blocks: &[i32], block: i32, flags: i32,
) -> (usize, i32).
The slice contains the active journal entries in order. Return the first
index whose value equals block, or blocks.len() to append if absent. The
second result is flags | 0x4 (B_DIRTY), preserving all other bits even
if the block is already logged. A block number is compared by its exact
32-bit representation. For [40, 7, 40] and block 40, choose slot 0.
For an empty slice, choose slot 0. C holds the journal lock, checks the
transaction and capacity, then stores the block number, updates the
count when appending, and stores the resulting buffer flags.""",
    "begin_op": """Provide pub fn begin_op(
    committing: bool, logged: i32, outstanding: i32,
    max_op_blocks: i32, log_capacity: i32,
) -> Option<i32>.
Return None if a commit is in progress or admitting another operation
would make logged + (outstanding + 1) * max_op_blocks exceed
log_capacity. Exact capacity is allowed. Otherwise return
Some(outstanding + 1). Inputs come from the locked journal and all
calculations fit i32. C puts the caller to sleep on None and reevaluates
with fresh state after waking. Do not perform sleeping or locking in Rust.""",
    "end_op": """Provide pub fn end_op(
    outstanding: i32, committing: bool,
) -> Option<(i32, bool)>.
Return None if committing is true. C raises the original panic in that
case. Otherwise decrement outstanding by one, and return the new count
and a boolean that is true exactly when the new count is zero. A paired
caller supplies a positive outstanding count. C holds the journal lock
while applying the result and wakes waiters if other operations remain.
If this is the last operation, C sets the committing flag before
releasing the lock, commits without the lock, then clears the flag and
wakes waiters under the lock.""",
    "commit": """Import super::LogAction and provide
pub fn commit(count: i32) -> [LogAction; 5].
Return [Stop; 5] if count is zero or negative. For a positive count,
return exactly [WriteLog, WriteHead, InstallTrans, ClearCount, WriteHead].
Variants belong to LogAction. WriteLog copies the modified home blocks
to the journal. The first WriteHead makes the transaction durable.
InstallTrans copies the journal blocks to their home locations.
ClearCount resets the in-memory header count. The second WriteHead
persists that cleared count. Return the plan for C to execute in order.""",
    "recover_from_log": """Import super::LogAction and provide
pub fn recover_from_log() -> [LogAction; 5].
Return exactly [ReadHead, InstallTrans, ClearCount, WriteHead, Stop].
Variants belong to LogAction. The header must be read before replay.
InstallTrans uses the count just read, so it does nothing for an
empty header. Reset the count only after replay. WriteHead then
persists the cleared header, and Stop ends the plan. C executes these
actions in order and handles the disk operations.""",
    "initlog": """Import super::LogAction and provide
pub fn initlog(header_bytes: u32, block_bytes: u32) -> Option<[LogAction; 5]>.
Return None when header_bytes >= block_bytes. C will panic before doing
any I/O. Otherwise return Some([InitLock, LoadGeometry, Recover, Stop, Stop]).
Variants belong to LogAction. InitLock initializes the journal spin
lock. LoadGeometry reads the selected device's superblock and records
its journal start, its journal size, and the device. Recover performs
boot recovery only after the lock and geometry have been set. C owns and
executes these operations, and Stop ends the plan.""",
    "filealloc": """Provide pub fn filealloc(
    slots: usize, ref_at: impl FnMut(usize) -> i32,
) -> Option<usize>.
Visit the slots from 0 to slots - 1 in order. Return Some(index) at the
first slot with a reference count of zero, and stop calling ref_at after
that match. Return None when no slot is free, including an empty table.
C holds the file-table lock and sets the selected slot's count to one.""",
    "filedup": """Provide pub fn filedup(refs: i32) -> Option<i32>.
Return None when refs is less than one. Otherwise return Some(refs + 1).
Valid reference counts fit i32 after incrementing. C owns the lock,
panics on None, and returns the same file handle after storing the count.""",
    "fileclose": """Import super::CloseAction and provide
pub fn fileclose(refs: i32, kind: i32) -> Option<(i32, CloseAction)>.
Return None when refs is less than one. Otherwise decrement refs by one.
If the new count is positive, return it with CloseAction::Retain for
any kind. At zero, pair 0 with ClosePipe for FD_PIPE (1), PutInode for
FD_INODE (2), or Release for any other kind. All action variants belong
to CloseAction. When the count reaches zero, C copies the file and
marks its slot free while holding the lock. C releases the lock before
closing any pipe or dropping any inode reference.""",
    "filestat": """Provide pub fn filestat(kind: i32) -> bool.
Return true exactly for FD_INODE (2). For all other values, including
FD_NONE (0) and FD_PIPE (1), return false. C locks the inode, collects
its metadata, unlocks it, and returns zero on true. On false, C returns
-1 without accessing the inode or writing output metadata.""",
    "fdalloc": """Provide pub fn fdalloc(
    slots: usize, occupied: impl FnMut(usize) -> bool,
) -> Option<usize>.
Visit slot indices from zero upward in order. Return Some(index) at the
first slot for which occupied(index) is false and stop visiting slots.
Return None if all slots are occupied or slots is zero. C writes the
file into the selected slot and takes over the caller's reference.""",
    "argfd": """Provide pub fn argfd(
    fd: i32, slots: usize, occupied: impl FnOnce(usize) -> bool,
) -> Option<usize>.
Return None without calling occupied if fd is negative or its index is
at least slots. For an in-range descriptor call occupied exactly once
with its index. Return Some(index) if the slot contains a file and None
otherwise. C fetches the syscall argument, looks up the file, and writes
the optional descriptor and file outputs only after a successful check.""",
    "sys_dup": """Provide pub fn sys_dup(
    allocate: impl FnOnce() -> i32, retain: impl FnOnce(),
) -> i32.
C has already validated the source descriptor. Call allocate exactly
once. If it returns a negative number, return -1 without calling retain.
Otherwise call retain exactly once after allocate, then return the
descriptor returned by allocate, including descriptor zero. C assigns
the file to the new slot and uses filedup to increment its reference.""",
    "sys_read": """Provide pub fn sys_read(
    lookup: impl FnOnce() -> bool, count: impl FnOnce() -> Option<i32>,
    check_buffer: impl FnOnce(i32) -> bool,
) -> Option<i32>.
Call lookup first. Stop with None if it returns false. Next call count
and stop with None if the argument is missing. With Some(n), call
check_buffer(n) exactly once, including when n is zero or negative.
Return Some(n) only if it accepts the span. C validates the user address
and performs fileread after Rust returns successfully.""",
    "sys_write": """Provide pub fn sys_write(
    lookup: impl FnOnce() -> bool, count: impl FnOnce() -> Option<i32>,
    check_buffer: impl FnOnce(i32) -> bool,
) -> Option<i32>.
Call lookup first. Stop with None if it returns false. Next call count
and stop with None if the argument is missing. With Some(n), call
check_buffer(n) exactly once, including when n is zero or negative.
Return Some(n) only if it accepts the span. C validates the user address
and performs filewrite after Rust returns successfully.""",
    "sys_fstat": """Provide pub fn sys_fstat(
    stat_size: i32, lookup: impl FnOnce() -> bool,
    check_buffer: impl FnOnce(i32) -> bool,
) -> bool.
Call lookup first. If it returns false, return false without checking
the buffer. Otherwise call check_buffer(stat_size) exactly once and
return its result. Use the size supplied by C instead of assuming a
layout. C fills the verified user buffer through filestat on success.""",
    "sys_close": """Provide pub fn sys_close(
    lookup: impl FnOnce() -> Option<i32>, detach: impl FnOnce(i32),
).
Call lookup once. For Some(fd), call detach exactly once with that fd,
including fd zero. For None, stop without detaching anything. C removes
the descriptor in detach and closes the saved file after Rust returns.""",
    "sys_mkdir": """Provide pub fn sys_mkdir(
    path: impl FnOnce() -> bool,
) -> Option<(i16, i16, i16)>.
Call path once to validate the user path. Return None when it fails.
For a valid path, return Some((1, 0, 0)), the inode type T_DIR (1), major
number zero, and minor number zero. C performs creation and cleanup
inside the original filesystem transaction.""",
    "sys_mknod": """Provide pub fn sys_mknod(
    path: impl FnOnce() -> bool, major: impl FnOnce() -> Option<i32>,
    minor: impl FnOnce() -> Option<i32>,
) -> Option<(i16, i16, i16)>.
Validate the path first. Fetch major second and minor third. Stop at
the first failure, returning None without fetching subsequent arguments.
On success return the device inode type T_DEV (3) and the major and
minor numbers converted to signed i16 with Rust's as cast. This
preserves xv6's narrowing conversion, including negative arguments.
C performs creation and cleanup inside the original transaction.""",
    "sys_chdir": """Provide pub fn sys_chdir(kind: i16) -> bool.
The entire module is one safe function that returns whether kind equals
1. It receives a type number from an already locked inode. Use only the
argument and the integer comparison. The C adapter handles path lookup,
transactions, inode locks and references, and the working-directory
update. The Rust module needs no imports, extern declarations, pointers,
or other functions.""",
    "sys_pipe": """Provide pub fn sys_pipe(
    allocate_read: impl FnOnce() -> i32, allocate_write: impl FnOnce() -> i32,
) -> bool.
Call allocate_read first. If it returns a negative result, return false
without calling allocate_write. Otherwise call allocate_write once and
return true exactly when it returns a nonnegative descriptor. Zero is
a valid descriptor. C owns the pipe endpoints, publishes their
descriptors on success, and rolls back allocations on failure.""",
    "pipeclose": """Provide pub fn pipeclose(
    read_open: bool, write_open: bool, writable: bool,
) -> (bool, bool, bool).
If writable is true, set the write end to closed and preserve the read
end. Otherwise set the read end to closed and preserve the write end.
Return the updated read flag, updated write flag, and a flag that is
true exactly when both ends are closed. C holds the pipe lock, wakes
the appropriate waiters, and frees the pipe after unlocking.""",
    "pipealloc": """Provide pub fn pipealloc(
    allocate_read: impl FnOnce() -> bool, allocate_write: impl FnOnce() -> bool,
    allocate_buffer: impl FnOnce() -> bool,
) -> bool.
Call the read file allocator, the write file allocator, and the page
allocator in that order. Stop at the first false result and return
false. Return true only when all three succeed. C stores the allocations,
initializes both endpoints and the pipe, and frees resources on failure.""",
    "piperead": """Provide pub fn piperead(
    nread: u32, nwrite: u32, write_open: bool, requested: i32,
) -> Option<u32>.
Return None when the counters are equal and the write end is open.
This requests a wait even when requested is zero or negative. Otherwise
return Some(min(requested.max(0) as u32, nwrite.wrapping_sub(nread))).
A closed and empty pipe returns Some(0). C holds the lock, sleeps and
retries the decision when needed, and copies the chosen bytes.""",
    "pipewrite": """Provide pub fn pipewrite(
    nread: u32, nwrite: u32, remaining: u32, capacity: u32,
) -> u32.
Compute occupancy using nwrite.wrapping_sub(nread). The occupancy is
at most capacity. Return the smaller of remaining and capacity minus
occupancy. Zero is returned when the pipe is full or remaining is zero.
C owns the lock, waits and retries a full pipe, and copies the bytes.""",
    "kalloc": """Provide pub fn kalloc<T: Copy>(
    head: Option<T>, next: impl FnOnce(T) -> Option<T>,
) -> Option<(T, Option<T>)>.
Return None for an empty free list without calling next. For Some(page),
call next(page) exactly once and return Some((page, successor)), including
when successor is None. Handles are opaque. C owns the allocator lock
and the adapter reads and updates the list's raw pointers.""",
    "kfree": """Provide pub fn kfree(
    address: u32, kernel_end: u32, kernel_base: u32,
    physical_top: u32, page_size: u32,
) -> bool.
The page size is positive. Accept exactly when address is aligned to
page_size, address is at least kernel_end, and
address.wrapping_sub(kernel_base) is strictly below physical_top.
All addresses are 32-bit unsigned values. C fills and links the valid
page while retaining the original locking behavior.""",
    "freerange": """Provide pub fn freerange(
    start: u32, end: u32, page_size: u32,
) -> Option<(u32, u32)>.
The page size is a positive power of two. Round start upward to the
first aligned address, preserving it when already aligned. If rounding
overflows, or the range contains no full page, return None.
Otherwise return Some((first_aligned_address, (end - first_aligned_address) / page_size)).
The end is exclusive and a partial page at the end is excluded.
C frees the planned pages in increasing order.""",
    "holding": """Provide pub fn holding(locked: bool, current_owner: impl FnOnce() -> bool) -> bool.
Return false when locked is false without calling current_owner. If locked,
call current_owner once and return that result. C has disabled interrupts
before checking the lock and restores them afterward. The callback alone
compares the recorded CPU owner with the current CPU.""",
    "pushcli": """Provide pub fn pushcli(depth: i32, saved: i32, previous: i32) -> (i32, i32).
Return the incremented depth first and the saved interrupt flag second.
At depth zero save the supplied previous flag. At a positive depth preserve
saved. The flag values are raw integer masks, including 0x200. Preserve
the integer bits. C reads and disables the hardware flags before calling Rust.""",
    "popcli": """Provide pub fn popcli(depth: i32, saved: i32) -> Option<(i32, bool)>.
Return None when depth is zero or negative. For positive depth return
Some((depth - 1, enable)), where enable is true only when the new depth is
zero and saved is nonzero. C checks the hardware flags before calling Rust,
panics on None, stores the new depth, and reenables interrupts when asked.""",
    "holdingsleep": """Provide pub fn holdingsleep(
    locked: bool, owner: i32, current_pid: impl FnOnce() -> i32,
) -> bool.
Return false for an unlocked sleep lock without fetching the current PID.
For a locked one, fetch the PID once and return whether it equals owner.
C holds the internal spinlock during this check.""",
    "acquiresleep": """Provide pub fn acquiresleep(
    locked: bool, current_pid: impl FnOnce() -> i32,
) -> Option<i32>.
For a locked sleep lock return None without calling current_pid. For an
unlocked sleep lock fetch the current PID once and return Some(pid).
C holds the internal spinlock, sleeps and retries on None, then stores
the resulting PID and marks the sleep lock locked.""",
    "releasesleep": """Provide pub fn releasesleep() -> (bool, i32).
Return the new locked flag and the new owner PID, which are false and
zero. C stores both fields while holding the internal spinlock, then
wakes the waiters before releasing the spinlock.""",
    "walkpgdir": """Provide pub fn walkpgdir(va: u32) -> (u32, u32).
Return the x86 directory index first (bits 31..22) and table index
second (bits 21..12). The bottom 12 bits are the page offset and affect
neither index. C walks the selected entries and allocates a table if needed.""",
    "mappages": """Provide pub fn mappages(va: u32, size: u32) -> (u32, u32).
Return the first and last page bases, both inclusive. Round va down to
a 4096-byte page for the first. Compute va.wrapping_add(size).wrapping_sub(1)
and round it down for the last. Use 32-bit wrapping arithmetic, including
a range ending just below address zero. C writes the page-table entries.""",
    "clearpteu": """Provide pub fn clearpteu(entry: u32) -> u32.
Return entry with only the user-access bit (0x004) cleared. Preserve the
page address and all other flags. C looks up the entry before calling Rust.""",
    "uva2ka": """Provide pub fn uva2ka(entry: u32) -> Option<u32>.
Return None unless both the present bit (0x001) and user-access bit
(0x004) are set. Otherwise return Some with the physical page base
from the high 20 bits. The writable flag is independent. C checks that
the page table exists and converts accepted physical addresses.""",
    "copyout": """Provide pub fn copyout(va: u32, remaining: u32) -> (u32, u32, u32).
Return the destination page base rounded down to 4096 bytes, the offset
of va within the page, and the smaller of remaining and the room left in
that page. For zero remaining the length is zero. C obtains the mapping
and copies bytes after receiving the result.""",
    "loaduvm": """Provide pub fn loaduvm(address: u32, size: u32) -> Option<(u32, u32)>.
This function only checks alignment and splits a byte count. If
address & 0xfff != 0, return None, even when size is zero. Otherwise
return Some((size & !0xfff_u32, size & 0xfff_u32)). Both tuple fields
are byte counts. The split depends only on size, so never add size to
address or round size up. An aligned address accepts every u32 size.
Examples:
  loaduvm(0x4001, 0) -> None
  loaduvm(0x4000, 0) -> Some((0, 0))
  loaduvm(0x4000, 4099) -> Some((4096, 3))
  loaduvm(0x4000, 0xffff_ffff) -> Some((0xffff_f000, 0xfff))
C performs the actual page reads. The Rust module needs no imports,
pointer operations, loops, or calls into C.""",
    "allocuvm": """Provide pub fn allocuvm(old: u32, new: u32, limit: u32) -> Option<(u32, u32)>.
First reject new >= limit with None. For new < old, return Some((old, old)),
which describes an empty allocation and preserves the old size. Otherwise
return Some((old.wrapping_add(0xfff) & !0xfff_u32, new)), the first aligned
address and exclusive limit. Valid growth starts below the user limit,
so the rounding fits. C allocates the pages and rolls back on failure.
Examples: allocuvm(4097, 8193, 0x80000000) -> Some((8192, 8193));
allocuvm(4097, 4096, 0x80000000) -> Some((4097, 4097)).""",
    "deallocuvm": """Provide pub fn deallocuvm(address: u32, has_table: bool) -> u32.
Return the next address for a page-aligned current address. If has_table
is true, return address.wrapping_add(4096). Otherwise skip the missing
4 MiB table: return (address & !0x003f_ffff_u32).wrapping_add(0x0040_0000).
C checks the range, looks up and frees any present page, and iterates
using the returned address. The result is the next address, with no
subtracted compensation for a C loop increment.""",
    "freevm": """Provide pub fn freevm(entry: u32) -> Option<u32>.
Return None if the present bit (0x001) is clear. Otherwise return Some
of the physical table address from entry & !0xfff_u32, even if the
address is zero. The user-access bit is independent of presence.
C frees user pages, then each returned page-table page, then the directory.""",
    "copyuvm": """Provide pub fn copyuvm(entry: u32) -> Option<(u32, u32)>.
Return None when the present bit (0x001) is clear. For a present page,
return Some((entry & !0xfff_u32, entry & 0xfff)), the physical page
base and all twelve low flag bits. A protected page remains protected.
C checks that the source table exists, allocates and copies a page, and
installs it in the child with the returned flags.""",
    "setupkvm": """Provide pub fn setupkvm(
    mappings: usize, map: impl FnMut(usize) -> bool,
) -> bool.
Call map once per index in increasing order from 0 up to mappings - 1.
If any callback returns false, return false immediately. Otherwise
return true, including for zero mappings without making any callback.
C owns the mapping descriptors, the directory, and cleanup on failure.""",
    "growproc": """Provide pub fn growproc(current: u32, delta: i32) -> (i32, u32).
Return (direction, target). Direction is 1 for positive delta, -1 for
negative delta, and 0 for zero. Target is current.wrapping_add(delta as u32).
Use unsigned 32-bit wrapping even when shrinking below zero. C keeps
xv6's original handling of the resize result and switches the page table.
Examples: growproc(4096, -1) -> (-1, 4095);
growproc(0, -1) -> (-1, 0xffff_ffff); growproc(4096, 0) -> (0, 4096).""",
    "allocproc": """Provide pub fn allocproc(slots: usize, unused: impl FnMut(usize) -> bool) -> Option<usize>.
Check indexes from zero in ascending order and return Some(index) for
the first unused slot. Stop checking at that slot. Return None when
all slots are in use or there are zero slots. C holds the process-table
lock and initializes the selected slot and its kernel stack.""",
    "fork": """Provide pub fn fork(allocate: impl FnOnce() -> bool, copy_memory: impl FnOnce() -> bool) -> bool.
Call allocate first. If it fails, return false without calling copy_memory.
Otherwise call copy_memory once and return its result. C owns the
child process, copies its remaining state, and cleans up on failure.""",
    "wait": """Provide pub fn wait(
    slots: usize, killed: bool, child: impl FnMut(usize) -> Option<bool>,
) -> i32.
Scan indexes from zero in ascending order. The callback returns None for
a slot that is not a child, Some(false) for a live child, and Some(true)
for an exited child. Return the index of the first exited child immediately,
even if killed is true. If no exited child exists, return -1 to sleep
only when at least one live child exists and killed is false. Return -2
otherwise. C holds the process-table lock and does the sleep or cleanup.""",
    "wakeup1": """Provide pub fn wakeup1(
    slots: usize, sleeping_here: impl FnMut(usize) -> bool, wake: impl FnMut(usize),
).
Visit every index from zero in ascending order. Call sleeping_here
exactly once at each index. If it returns true, immediately call wake
once with that index. A table with zero slots calls neither callback.
C holds the process-table lock and checks the state and channel.""",
    "kill": """Provide pub fn kill(
    slots: usize, target: i32, process: impl FnMut(usize) -> (i32, bool),
) -> Option<(usize, bool)>.
Scan indexes from zero in ascending order. Each callback returns the PID
and whether the process is sleeping. Stop at the first PID equal to target
and return its index and sleeping flag. Return None for no match. Match
the integer exactly, including PID zero. C sets the killed flag and
makes a sleeping match runnable under the process-table lock.""",
    "sched": """Provide pub fn sched(
    holds_table: bool, depth: impl FnOnce() -> i32,
    running: impl FnOnce() -> bool, interrupts: impl FnOnce() -> bool,
) -> i32.
Return 1 if holds_table is false, without calling any callbacks.
Otherwise call depth and return 2 if its result is not exactly one.
Then call running and return 3 if it is true. Then call interrupts
and return 4 if it is true. Return zero when every check passes.
Stop after the first failure. C reports the panic or switches context.""",
    "scheduler": """Provide pub fn scheduler(
    start: usize, slots: usize, state: impl FnMut(usize) -> i32,
) -> Option<usize>.
Check slot indexes from start upward, stopping before slots. Return
the first slot with state RUNNABLE (3), and stop reading at that slot.
If there is no match, including when start >= slots, return None.
C owns the process-table lock, switches context after this function
returns, and resumes scanning at the chosen index plus one.""",
    "sleep": """Provide pub fn sleep(
    has_process: bool, has_lock: bool, same_lock: bool,
) -> Result<bool, i32>.
Return Err(1) if has_process is false, even if has_lock is also false.
Otherwise return Err(2) if has_lock is false. On success return
Ok(!same_lock). The boolean requests exchanging the original lock
with the process-table lock. C performs the lock operations, puts
the process to sleep, and restores its original lock on return.""",
    "exit": """Provide pub fn exit(is_child: bool, zombie: bool) -> (bool, bool).
Return (reparent, wake_init) for one process-table entry. Reparent
exactly when is_child is true. Wake init exactly when is_child and
zombie are both true. C holds the process-table lock and applies
these actions in order, then marks the exiting process a zombie.""",
    "sys_sbrk": """Provide pub fn sys_sbrk(
    delta: impl FnOnce() -> Option<i32>, current: impl FnOnce() -> u32,
    resize: impl FnOnce(i32) -> bool,
) -> i32.
Call delta first. Return -1 on None without calling anything else.
Otherwise call current before resize, then call resize once with the
unchanged delta. On resize failure return -1. On success return the old
break captured from current as i32, preserving its 32 bits. Zero and
negative deltas are passed through. C checks arguments and resizes memory.""",
    "sys_sleep": """Provide pub fn sys_sleep(start: u32, now: u32, requested: i32) -> bool.
Return true while the sleep should continue. The exact expression is
now.wrapping_sub(start) < requested as u32. This preserves xv6's
unsigned tick comparison, including a wrapping clock and a negative
argument. C holds the clock lock, checks for a killed process only if
still waiting, and sleeps and retries.""",
    "sys_kill": """Provide pub fn sys_kill(
    pid: impl FnOnce() -> Option<i32>, kill: impl FnOnce(i32) -> i32,
) -> i32.
Fetch pid once. Return -1 for None without calling kill. For Some(pid),
call kill once with that exact signed PID and return its result.
Forward zero and negative values to C too. C validates the syscall
argument and handles process state.""",
    "wakeup": """Provide pub fn wakeup(
    lock: impl FnOnce(), wake: impl FnOnce(), unlock: impl FnOnce(),
).
Call lock, then wake, then unlock, exactly once each. C locks the process
table and the wake callback runs the existing wakeup1 on the original channel.""",
    "yield": """Provide pub fn yield_cpu(
    lock: impl FnOnce(), runnable: impl FnOnce(), schedule: impl FnOnce(),
    unlock: impl FnOnce(),
).
Call lock, runnable, schedule, and unlock exactly once in that order.
The schedule callback can switch away and return on a later scheduling turn.
Keep the lock held until it returns. C changes the current process state.""",
    "myproc": """Provide pub fn myproc<T>(
    disable: impl FnOnce(), current: impl FnOnce() -> T,
    restore: impl FnOnce(),
) -> T.
Disable interrupts, get the current process once, then restore the interrupt
state. Return the opaque value from current unchanged after restore,
including a value representing a null process. C implements the callbacks.""",
    "sys_uptime": """Provide pub fn sys_uptime(
    lock: impl FnOnce(), ticks: impl FnOnce() -> u32, unlock: impl FnOnce(),
) -> i32.
Call lock, read ticks once while locked, then call unlock. Return the
captured ticks as i32 with their original 32 bits, even above i32::MAX.""",
    "fetchint": """Provide pub fn fetchint(address: u32, limit: u32) -> bool.
Accept only when all four bytes of the user integer fit below the exclusive
limit. The last valid start is limit minus four when limit is at least four.
Unaligned starts are allowed. A wrapping address cannot create extra room.
C reads the integer and writes the output only when Rust accepts the range.""",
    "argint": """Provide pub fn argint(esp: u32, argument: i32) -> u32.
Compute the 32-bit address esp + 4 + 4 * argument, where the first four bytes
are the saved return PC. Use wrapping unsigned arithmetic for each operation
and preserve the bits of a signed index. C calls fetchint at that address.""",
    "argptr": """Provide pub fn argptr(address: i32, length: i32, limit: u32) -> bool.
Treat address as a u32 bit pattern. Reject a negative length, a start at or
above the exclusive limit, and a range whose length exceeds limit minus its
start. A zero length is valid only below the limit. A range may end exactly
at the limit. Invalid ranges cannot become valid by wrapping. C obtains
the argument and sets the output pointer only after a successful check.""",
    "fetchstr": """Provide pub fn fetchstr(
    start: u32, limit: u32, publish: impl FnOnce(), read: impl FnMut(u32) -> u8,
) -> i32.
If start >= limit, return -1 without calling either callback. Otherwise
call publish once before any byte read. It sets the C output pointer even
when the string will have no terminator. Read absolute byte addresses from
start through at most limit - 1 in ascending order. Stop at the first zero
byte and return the count of preceding bytes. If none is found, return -1.
C supplies the validated process address-space size and reads the bytes.""",
    "argstr": """Provide pub fn argstr(
    address: impl FnOnce() -> Option<i32>, fetch: impl FnOnce(u32) -> i32,
) -> i32.
Call address once. On None return -1 without fetching. On Some, pass the
32-bit bit pattern to fetch as u32 and return its result unchanged. C
implements the argument read, output pointer, and fetchstr call.""",
    "syscall": """Provide pub fn syscall(
    number: i32, slots: usize, present: impl FnOnce(usize) -> bool,
) -> Option<usize>.
Return None for a number <= 0 or a number at or beyond slots, without
calling present. Otherwise call present once with the exact index. Return
that index only if present is true. C checks the existing dispatch table,
invokes the selected syscall, and handles unknown calls and the trap frame.""",
    "uartgetc": """Provide pub fn uartgetc(
    present: bool, status: impl FnOnce() -> u8, read: impl FnOnce() -> u8,
) -> i32.
Return -1 without reading ports if the UART is absent. If present, read the
line status once and return -1 without reading data unless bit 0 is set.
When data is ready, read one byte and return it as a nonnegative i32.""",
    "uartputc": """Provide pub fn uartputc(
    present: bool, byte: i32, status: impl FnMut() -> u8,
    delay: impl FnMut(), write: impl FnOnce(i32),
).
Return immediately if the UART is absent. Otherwise poll status bit 5 at most
128 times. After each failed poll call delay once, even on the last failed
poll. Stop polling immediately when bit 5 is set. Write byte once after
polling, even if the UART was never ready. C supplies the I/O and delay.""",
    "uartinit": """Provide pub fn uartinit(
    write: impl FnMut(u16, u8), status: impl FnOnce() -> u8,
) -> bool.
Program the UART registers by passing these (offset from COM1, byte) pairs
to write in order: (2, 0), (3, 0x80), (0, 12), (1, 0), (3, 0x03),
(4, 0), (1, 0x01). Then read status once. Return false only for 0xff.
C marks the UART present, acknowledges pending interrupts, enables its IRQ,
and announces startup on success.""",
    "kbdgetc": """Provide pub fn kbdgetc(
    data: u8, shift: u32, shiftcode: &[u8; 256], togglecode: &[u8; 256],
    lookup: impl FnOnce(u8, u8) -> u8,
) -> (u32, u8).
Return (updated_shift, character). SHIFT=0x01, CTL=0x02, CAPSLOCK=0x08,
and E0ESC=0x40. Evaluate these cases in order:
1. For data == 0xe0, return (shift | 0x40, 0) without calling lookup.
2. Otherwise if data & 0x80 != 0, this is a release. Use index = data when
   the incoming state has E0ESC and index = data & 0x7f otherwise. Return
   (shift & !(u32::from(shiftcode[index]) | 0x40), 0) without calling lookup.
3. Otherwise this is a press. Use index = data | 0x80 only when the incoming
   state has E0ESC. Use index = data for an ordinary press. Clear E0ESC in
   the state, OR in shiftcode[index], then XOR in togglecode[index]. Pass
   (updated_shift & 3, index) to lookup. If updated_shift has CAPSLOCK,
   flip the returned ASCII letter's case in either direction. Leave all
   other bytes unchanged. Return the updated state and resulting byte.
For example, with an incoming state of 0x40 and data 0x48, lookup receives
(0, 0xc8) if the two tables have zero at 0xc8. With an incoming state of
0x09 and data 0x1e, lookup receives (1, 0x1e) if the tables have zero at
0x1e, and an uppercase 'A' from lookup becomes lowercase 'a'.
C retains the controller reads and handles the no-data result.""",
    "cgaputc": """Provide pub fn cgaputc(position: i32, character: i32) -> (i32, Option<u16>).
A newline (10) advances to the next 80-column row even when already at its
start, with no glyph. Backspace (0x100) moves back one cell if position is
positive, with no glyph. Any other character advances one cell and returns
its low byte OR 0x0700 as the glyph for the old cell. The starting position
comes from an unsigned 16-bit cursor. C bounds-checks the resulting position,
scrolls the display if needed, and updates cursor and video memory.""",
    "consputc": """Provide pub fn consputc(
    character: i32, serial: impl FnMut(i32), display: impl FnOnce(i32),
).
Compare the original i32 with xv6's BACKSPACE sentinel 0x100 (256).
For exactly 0x100, call serial(8), serial(32), and serial(8) in that order.
For every other input call serial(character) once with the entire i32.
After the serial calls, call display(character) exactly once with the same
original i32. Do not mask or cast either argument to a byte. The callbacks
handle device encoding. Examples of complete callback sequences:
  0x100 -> serial(8), serial(32), serial(8), display(0x100)
  8     -> serial(8), display(8)
  0x1ff -> serial(0x1ff), display(0x1ff)
C handles the panicked state before calling Rust.""",
    "printint": """Provide pub fn printint(
    value: i32, base: u32, signed: bool, emit: impl FnMut(i32),
).
The caller uses base 10 or 16. Use lowercase ASCII digits, print zero as
one digit, and emit the optional minus before the digits. Print the
magnitude for a negative signed value, including i32::MIN. For unsigned
output interpret the original bits as u32. Emit each byte as i32 in
display order. Use a fixed temporary array and no allocation.""",
    "consolewrite": """Provide pub fn consolewrite(
    count: i32, read: impl FnMut(usize) -> u8, emit: impl FnMut(i32),
) -> i32.
For a positive count, read indexes from zero through count - 1 in ascending
order, emitting each unsigned byte as i32 before the next read. Return the
original count. Call neither callback for a nonpositive count. C handles
the inode and console locks.""",
    "consoleread": """Provide pub fn consoleread(
    count: i32, pop: impl FnMut() -> Option<u8>, undo_eof: impl FnOnce(),
    store: impl FnMut(usize, u8),
) -> i32.
For a nonpositive count return zero without callbacks. Otherwise fetch up
to count bytes in order. None means the reader was killed and returns -1
even after some bytes were copied. For control-D (4), do not store the byte.
If any bytes were already stored, call undo_eof once so the next read sees
it. Then return the number stored. Copy each other byte to the next
zero-based index, including a newline (10), and stop after that newline or
when count is reached. C owns locking, blocking, and the keyboard buffer.""",
    "consoleintr": """Provide pub fn consoleintr(
    character: i32, read: u32, committed: u32, edit: u32,
    peek: impl FnMut(u32) -> u8,
) -> InputAction.
The harness already imports InputAction into this module. Use it directly
as InputAction::Ignore, InputAction::Dump, InputAction::Erase(u32), or
InputAction::Append(u8, bool). Do not declare or import InputAction.
character is in 0..=255. read, committed, and edit are absolute u32
counters, not indexes modulo 128. In this order:
1. For Ctrl-P (16), return Dump even when the buffer is full.
2. For Ctrl-U (21), start at edit and work backwards to committed. Before
   each deletion, call peek(cursor.wrapping_sub(1)). Stop if that byte
   is newline (10); do not erase it. Return Erase(final_cursor) if the
   cursor moved, otherwise Ignore. Never peek committed - 1.
3. For backspace (8) or delete (127), return Ignore if edit == committed;
   otherwise return Erase(edit.wrapping_sub(1)). Do not call peek.
4. For other input, return Ignore if character == 0 or
   edit.wrapping_sub(read) >= 128. Otherwise map carriage return (13) to
   newline (10) and return Append(byte, commit). Commit if byte is 10 or
   4 (Ctrl-D), or if edit.wrapping_sub(read) == 127. Do not call peek.
For example, when committed == 3 and edit == 4, Ctrl-U peeks absolute slot
3. If that slot contains newline, return Ignore. A read counter of
0xffff_ff81 and an edit counter of 0 have 127 pending bytes, so appending
an ordinary byte commits the buffer. C applies the action under its lock
and defers a process dump until after unlocking.""",
    "memset": """Provide pub fn memset(address: usize, value: i32, count: usize)
    -> Option<(u32, usize)>.
Return None unless the destination address and byte count are both multiples
of four. For aligned inputs return Some((word, count / 4)). Every byte of
word is the low eight bits of value, including when value is negative.
Zero bytes follow the same alignment rule. C performs the actual stores.""",
    "memmove": """Provide pub fn memmove(destination: usize, source: usize, count: usize)
    -> bool.
Return true exactly when the destination starts strictly after the source
and its distance from the source is less than count. This requests a
backward copy. Return false for zero bytes, the same address, or an
exactly adjacent destination. Compare the distance after checking address
order. C performs the copy and returns the original destination.""",
    "memcpy": """Provide pub fn memcpy<T>(
    destination: T, source: T, count: usize,
    move_bytes: impl FnOnce(T, T, usize) -> T,
) -> T.
Call move_bytes once with the original destination, source, and count,
including when count is zero. Return what it returned unchanged.
The xv6 symbol implements memcpy by delegating to its overlap-safe memmove.""",
    "strlen": """Provide pub fn strlen(read: impl FnMut(usize) -> u8) -> usize.
Read indexes from zero in ascending order and return the index of the first
zero. The callback reads a NUL-terminated string. Stop at the first zero
without reading later bytes. Treat high-bit bytes as ordinary nonzero bytes.""",
    "memcmp": """Provide pub fn memcmp(
    count: usize, read: impl FnMut(usize) -> (u8, u8),
) -> i32.
Read the pairs from index zero up to but excluding count in ascending
order. Stop at the first mismatch and return the left byte minus the
right byte as signed i32, using unsigned bytes. A matching zero byte
does not end the comparison. Return zero for equal byte ranges or count
zero, and do not read anything for zero.""",
    "strncmp": """Provide pub fn strncmp(
    count: usize, read: impl FnMut(usize) -> (u8, u8),
) -> i32.
Read pairs in ascending order from index zero up to but excluding count.
Return left minus right at the first mismatch, using unsigned bytes
converted to i32. An equal zero pair ends comparison with zero. Return
zero on equality through the count, and make no read for count zero.""",
    "strncpy": """Provide pub fn strncpy(
    count: i32, read: impl FnMut(usize) -> u8, write: impl FnMut(usize, u8),
).
For nonpositive count do nothing. Otherwise write exactly count bytes.
At each index, read the source byte then write it to that index. Once
you copy the first zero, continue filling the remaining destination
positions with zero without reading the source again. If there is no zero
within count bytes, copy exactly count bytes without a terminator.
C returns the original destination.""",
    "safestrcpy": """Provide pub fn safestrcpy(
    count: i32, read: impl FnMut(usize) -> u8, write: impl FnMut(usize, u8),
).
For count <= 0 do nothing. Otherwise read and copy at most count - 1
bytes in order, including the first zero if encountered. Then write one
additional zero at the next index, whether or not a zero was copied.
Write nothing after that. For count == 1, write zero at index 0
without reading the source. With count 6 and a source containing a followed by NUL,
the destination bytes written are [b'a', 0, 0] at indexes 0, 1, and 2.
C returns the original destination.""",
    "sys_exec": """Provide pub fn sys_exec(
    base: u32, slots: usize,
    fetch_word: impl FnMut(u32) -> Option<u32>,
    store: impl FnMut(usize, u32) -> bool,
) -> bool.
C validates the path and obtains the argv base first. Walk at most slots
entries, from index zero in ascending order. Fetch each word at
base + 4 * index with u32 wrapping. Return false immediately if it fails.
Call store(index, word) for each fetched word, including the zero terminator.
Return false immediately if store fails. After successfully storing a zero
word return true without any later fetch or store. Exhausting slots
without a terminator is failure. For zero slots call neither callback.
C fetches the strings, writes the argv array, and runs exec on success.""",
    "exec": """Provide pub fn exec(kind: u32, address: u32, memory: u32, file: u32)
    -> Result<Option<u32>, ()>.
Return Ok(None) for any header type other than ELF_PROG_LOAD (1), even
if its size fields are invalid. A loadable segment is invalid if memory
size is less than file size or if address + memory overflows u32.
Return Err(()) for either. Otherwise return Ok(Some(end)), where end is
address + memory. An unaligned address can pass this check. C allocates
through end, then runs the original alignment check and file read.""",
    "mycpu": """Provide pub fn mycpu(
    apic_id: i32, count: usize, cpu_apic: impl FnMut(usize) -> u8,
) -> Option<usize>.
Scan from slot 0 up to but excluding count. Compare each u8 ID as i32
with the full apic_id. Return Some(index) for the first match and stop.
Return None if there is no match, including when count is zero. APIC IDs
may be sparse. C checks interrupts and reads the current APIC ID first.""",
    "seginit": """Provide pub fn seginit(write: impl FnMut(usize, u8, u8)).
Call write(index, type_bits, privilege) for exactly these tuples in order:
(1, 0x0a, 0), (2, 0x02, 0), (3, 0x0a, 3), (4, 0x02, 3).
Indices 1 and 2 are kernel code and data, 3 and 4 are user code and data.
C encodes flat segment descriptors and loads the per-CPU GDT.""",
    "kvmalloc": """Provide pub fn kvmalloc<T>(
    allocate: impl FnOnce() -> T, install: impl FnOnce(T),
    activate: impl FnOnce(),
).
Call allocate once, pass its unchanged result to install, then call activate.
Install and activate even if the opaque value represents null, preserving
the original call order. C owns the kernel page-directory pointer and CR3.""",
    "switchkvm": """Provide pub fn switchkvm(virtual_address: u32, kernel_base: u32) -> u32.
Return virtual_address.wrapping_sub(kernel_base). Preserve every bit of the
physical address handed to C. C writes CR3.""",
    "switchuvm": """Provide pub fn switchuvm(
    has_process: bool, kernel_stack: u32, page_directory: u32,
    stack_size: u32, kernel_base: u32,
) -> Result<(u32, u32), i32>.
Check in order: if !has_process, return Err(1); if kernel_stack == 0,
return Err(2); if page_directory == 0, return Err(3).
Otherwise return (kernel_stack.wrapping_add(stack_size),
page_directory.wrapping_sub(kernel_base)). The first is the stack top
for the TSS and the second the physical page-directory address for CR3.
C performs the interrupt, descriptor, and register operations.""",
    "inituvm": """Provide pub fn inituvm<T: Copy>(
    size: u32, allocate: impl FnOnce() -> T, clear: impl FnOnce(T),
    map: impl FnOnce(T), copy: impl FnOnce(T, u32),
) -> bool.
Reject size >= 4096 with false before any callback. For every smaller size,
including zero, call allocate, clear, map, and copy exactly once in order.
Pass the same opaque allocation token to the last three and the original
size to copy. Return true. C allocates a physical page, zeros it, maps it
at user address zero, and copies the init program.""",
    "userinit": """Provide pub fn userinit(
    page_size: u32, user_code: u16, user_data: u16, privilege: u16,
    interrupts: u32,
) -> (u16, u16, u32, u32, u32).
Return (cs, ds, eflags, esp, eip). Encode cs and ds as their given segment
index shifted left three and OR'd with privilege. Return interrupts
unchanged as eflags, page_size unchanged as esp, and zero as eip.
The segment indexes are small. C zeroes the trap frame and uses ds for
the es and ss fields too. C creates and publishes the first process.""",
    "forkret": """Provide pub fn forkret(
    unlock: impl FnOnce(), first: impl FnOnce() -> bool,
    init_inodes: impl FnOnce(), init_log: impl FnOnce(),
).
Call unlock once before calling first once. If first returns true, call
init_inodes then init_log once each. If false, call neither. The first
callback consumes the one-time flag before either initializer. C provides
the lock and filesystem routines and retains the trap return frame.""",
    "tvinit": """Provide pub fn tvinit(
    vectors: usize, syscall: usize, write: impl FnMut(usize, bool, u8),
).
Write every index from zero through vectors - 1 as (index, false, 0),
in ascending order. These are kernel interrupt gates. Then overwrite the
syscall index as (syscall, true, 3) if it is within the table. This is a
user-accessible trap gate. For an empty table call write zero times.
C writes the original handlers and initializes the tick lock afterwards.""",
    "trap": """Provide pub fn trap(
    user: bool, timer: bool, state: impl FnMut() -> Option<(bool, bool)>,
    terminate: impl FnOnce(), give_up: impl FnOnce(),
).
This runs after C has handled the interrupt or exception. Each state()
returns None for no process or Some((killed, running)). Make these calls
in exactly this order:
1. Call state(). If user is true and the first snapshot is killed, call
   terminate() and return immediately. This case reads state only once.
2. Call state() again. Use only this second snapshot's running flag.
   Call give_up() if and only if timer is true and it reports running.
3. Always call state() a third time after step 2. This call is required in
   both branches of the give_up decision. Use only the third snapshot's
   killed flag and call terminate() if user is true and it reports killed.
A missing process has both flags false. Even for a non-timer trap, kernel
mode, or an absent process, make all three reads unless step 1 terminates.
For a user timer with a running process that is killed during give_up,
the calls are state(), state(), give_up(), state(), terminate(). For a
user timer with a running first snapshot but a sleeping second snapshot
and no kill, the calls are state(), state(), state(). C handles the
actual exit and context switch.""",
    "lapicid": """Provide pub fn lapicid(
    present: bool, read_id: impl FnOnce() -> u32,
) -> i32.
If the local APIC is absent, return zero without reading. Otherwise read
its ID register once and return the unsigned high byte as i32.""",
    "lapiceoi": """Provide pub fn lapiceoi(present: bool, acknowledge: impl FnOnce()).
Call acknowledge exactly once when the local APIC is present. Do nothing
otherwise. C acknowledges the interrupt by writing zero to EOI.""",
    "lapicinit": """Provide pub fn lapicinit(
    present: bool, read: impl FnMut(u32) -> u32, write: impl FnMut(u32, u32),
).
Implement only the initialization logic using the supplied read and write
callbacks. No extern declarations, MMIO addresses, unsafe, or no_mangle
are needed. The numbers passed to the callbacks are word register indices.
Return immediately if present is false. Otherwise follow this exact order:
1. Write (60, 0x13f) to enable the APIC with spurious vector 63. Then
   write (248, 0x0b), (200, 0x20020), (224, 10_000_000) for the timer.
2. Write (212, 0x10000), (216, 0x10000) to mask LINT0 and LINT1.
3. Set version = read(12). Write (208, 0x10000) only if
   ((version >> 16) & 0xff) >= 4. For example, 0xff03_ff14 skips the write
   and 0x0004_ab12 performs it.
4. Write (220, 51), (160, 0), (160, 0), (44, 0) in order to set the
   error vector, clear errors with two writes, and acknowledge interrupts.
5. Write (196, 0) then (192, 0x88500). Poll with
   while read(192) & 0x1000 != 0 {}. A value of 0x1001 requires another
   read. A value of 1 ends polling. Then write (32, 0) and return.
C performs all volatile hardware access and flushes posted writes.""",
    "lapicstartap": """Provide pub fn lapicstartap(
    apic_id: u8, address: u32,
    write: impl FnMut(u32, u32), delay: impl FnMut(i32),
).
The warm reset vector is already set by C. Use word register indexes.
Write (196, u32::from(apic_id) << 24), then (192, 0xc500), delay(200),
write (192, 0x8500), delay(100). Then perform this exact sequence twice:
write (196, u32::from(apic_id) << 24), write (192, 0x600 | (address >> 12)),
delay(200). The target uses the unsigned APIC ID and the startup vector
uses the physical page number.""",
    "ioapicinit": """Provide pub fn ioapicinit(version: u32, write: impl FnMut(u32, u32)).
The I/O APIC version stores the highest supported interrupt input in bits
16..=23. For every IRQ index from zero through that maximum inclusive,
write (0x10 + 2 * irq, 0x10000 | (32 + irq)) then
(0x11 + 2 * irq, 0). Keep IRQs in ascending order. C reads the version and
identification registers and handles the identification warning.""",
    "ioapicenable": """Provide pub fn ioapicenable(
    irq: u32, cpu: u32, write: impl FnMut(u32, u32),
).
Use the supplied callback exactly twice in this order:
1. write(0x10 + 2 * irq, 0x20 + irq)
2. write(0x11 + 2 * irq, cpu << 24)
The first call writes the enabled low entry with only the interrupt vector.
The second puts the unsigned destination APIC ID in bits 24..=31. Do not
mask the vector, reverse the writes, or add intermediate writes. C handles
the hardware access and supplies a valid IRQ and CPU ID (0..=255).
For irq=14, cpu=3, write(0x2c, 0x2e) then write(0x2d, 0x0300_0000).
For irq=23, cpu=255, write(0x3e, 0x37) then write(0x3f, 0xff00_0000).""",
    "picinit": """Provide pub fn picinit(write: impl FnMut(u16, u8)).
Send (0x21, 0xff) to the master PIC mask, then (0xa1, 0xff) to the slave
mask. Call write exactly twice in that order. C handles port I/O.""",
    "idewait": """Provide pub fn idewait(check_error: bool, read: impl FnMut() -> u8) -> i32.
Read status repeatedly until (status & 0xc0) == 0x40. Busy is bit 7
and ready is bit 6. Do not return early for error bits on a non-ready
sample. Once ready, use that same sample. When check_error is true and
either device fault (0x20) or error (0x01) is set, return -1. Otherwise
return zero. C supplies reads of the status register.""",
    "ideinit": """Provide pub fn ideinit(
    select: impl FnMut(u8), status: impl FnMut() -> u8,
) -> bool.
C has established the interrupt route and waited for the IDE controller.
Call select(0xf0) to select disk 1. Read status up to 1000 times and stop
at the first nonzero value. Call select(0xe0) to switch back to disk 0,
on both success and exhaustion. Return true exactly when a nonzero
status was encountered. C records disk 1 as present if true.""",
    "idestart": """Provide pub fn idestart(
    block: u32, blocks: u32, sectors: u32, device: u32, dirty: bool,
) -> Result<[u8; 6], i32>.
Return Err(1) if block >= blocks, then Err(2) if sectors > 7. Otherwise
calculate the first sector as block.wrapping_mul(sectors). Return these
six task-file bytes in order:
  sectors as u8, sector bits 0..=7, bits 8..=15, bits 16..=23,
  0xe0 | ((device & 1) << 4) | ((sector >> 24) & 0x0f),
  command.
For one sector use 0x20 for read and 0x30 for write. For any other
allowed sector count use 0xc4 for read and 0xc5 for write. Dirty selects
write. C handles the buffer check, waits for readiness, writes registers,
and transfers the data for a write.""",
    "ideintr": """Provide pub fn ideintr<T: Copy>(
    request: Option<(T, bool)>, ready: impl FnOnce() -> bool,
    read: impl FnOnce(T), finish: impl FnOnce(T), start_next: impl FnOnce(),
).
C holds the IDE lock and has removed the active request from the queue.
If request is None, return without calling anything. Otherwise the bool
is the dirty flag. For a clean request, call ready once and call read
with the request token only if ready returns true. For a dirty request
call neither ready nor read. Then call finish once with the same token
even if the read was skipped. C marks the buffer valid, clears dirty,
and wakes its waiter in finish. Call start_next once after finish. C
starts the next request if present and releases the lock.""",
    "iderw": """Provide pub fn iderw(
    locked: bool, flags: u32, device: u32, has_second_disk: bool,
) -> i32.
Return 1 if the buffer sleep lock is not held. Otherwise return 2 when
(flags & 0x6) == 0x2 (valid and clean), ignoring unrelated bits. Otherwise
return 3 when device != 0 and the second disk is absent. Return zero in
every other case. Checks are in that order. C handles panics and the
locked IDE queue, starts the first request, and waits for completion.""",
    "binit": """Provide pub fn binit(
    count: usize, init_cache: impl FnOnce(), init_buffer: impl FnMut(usize),
).
Call init_cache once even if count is zero. Then call init_buffer for
all indexes from 0 up to but excluding count, in ascending order.
C initializes the cache lock and list sentinel in init_cache and
initializes and links each buffer at the front of the list.""",
    "readsb": """Provide pub fn readsb(block: &[u8; 28]) -> [u32; 7].
Decode seven 32-bit unsigned little-endian words at byte offsets
0, 4, 8, 12, 16, 20, and 24. Return them in that order. Preserve all
bits including high bits and zero. C obtains the first 28 bytes from
the locked superblock buffer on disk block 1 and releases the buffer
after receiving the result.""",
    "bzero": """Provide pub fn bzero<T: Copy>(
    load: impl FnOnce() -> T, clear: impl FnOnce(T),
    log: impl FnOnce(T), release: impl FnOnce(T),
).
Call load once, then call clear, log, and release once each in that
order with the exact same opaque token. C reads a locked block buffer,
zeros every byte, records it in the log, and releases the buffer.""",
    "iinit": """Provide pub fn iinit(
    count: usize, init_cache_lock: impl FnOnce(),
    init_inode_lock: impl FnMut(usize), read_superblock: impl FnOnce(),
).
First initialize the cache spinlock. Then initialize every inode sleep
lock, indexes 0 through count - 1 in ascending order. Finally call
read_superblock exactly once, even when count is zero. The C adapter
supplies the original device and prints the superblock after this returns.""",
    "stati": """Provide pub fn stati(
    device: u32, inum: u32, kind: i16, links: i16, size: u32,
) -> (i32, u32, i16, i16, u32).
Return (device as i32, inum, kind, links, size) in that exact order.
Preserve every bit of every field, including the device high bit,
negative short values, and zero. C reads the locked inode and updates
only the original named fields of the stat buffer.""",
    "kinit1": """Provide pub fn kinit1(
    init_lock: impl FnOnce(), set_locking: impl FnOnce(bool),
    add_pages: impl FnOnce(),
).
Call init_lock once, then set_locking(false) once, then add_pages once.
C initializes the allocator spinlock, disables locking, and adds the
early mapped pages. Do not turn locking on during the first phase.""",
    "kinit2": """Provide pub fn kinit2(add_pages: impl FnOnce(), set_locking: impl FnOnce(bool)).
Call add_pages once before calling set_locking(true) once. C supplies the
remaining address range and updates the allocator lock flag. The pages
must all be added before enabling the lock.""",
    "initsleeplock": """Provide pub fn initsleeplock<T>(
    name: T, init_spinlock: impl FnOnce(), assign: impl FnOnce(T, u32, i32),
).
Initialize the embedded spinlock first. Then call assign with the exact
original name token, locked=0, and pid=0. Call each callback once.
C owns the sleep lock, inner lock name, and name pointer.""",
    "initlock": """Provide pub fn initlock<T>(name: T, assign: impl FnOnce(T, u32, Option<T>)).
Call assign exactly once with the original name, locked=0, and owner=None.
C writes the fields in the lock and leaves the saved caller PCs alone.""",
    "acquire": """Provide pub fn acquire(
    disable_interrupts: impl FnOnce(), holding: impl FnOnce() -> bool,
    exchange: impl FnMut() -> u32, barrier: impl FnOnce(),
) -> bool.
Disable interrupts first, then check ownership exactly once. If holding
is true, return false without exchanging or calling the barrier. Otherwise
call exchange until the returned previous lock state is zero. Then call
the barrier once and return true. C owns the atomic exchange, barrier,
panic on false, and recording of the CPU and original C caller stack.""",
    "release": """Provide pub fn release(
    holding: impl FnOnce() -> bool, clear_owner: impl FnOnce(),
    barrier: impl FnOnce(), unlock: impl FnOnce(), restore_interrupts: impl FnOnce(),
) -> bool.
Check ownership first. If false, return false without other callbacks.
Otherwise call clear_owner, barrier, unlock, and restore_interrupts
exactly once each in that order. Return true. C clears the owner and
first saved PC, performs the memory barrier and atomic store, restores
interrupt state, and panics on false.""",
    "iunlock": """Provide pub fn iunlock<T: Copy>(
    inode: Option<T>, holding: impl FnOnce(T) -> bool,
    references: impl FnOnce(T) -> i32, unlock: impl FnOnce(T),
) -> bool.
Return false for None without calling anything. For Some(inode), call
holding with the inode token. If false, return false without reading the
reference count. Otherwise read references once and return false if
the signed result is less than one. On success call unlock once with
the same token and return true. C owns the inode, lock, and panic.""",
    "iunlockput": """Provide pub fn iunlockput<T: Copy>(
    inode: T, unlock: impl FnOnce(T), put: impl FnOnce(T),
).
Call unlock first and then put, using the same original inode token for
both. C supplies the original operations and owns their state.""",
    "namei": """Provide pub fn namei<T, R>(
    path: T, name: T, lookup: impl FnOnce(T, bool, T) -> R,
) -> R.
Call lookup exactly once with (path, false, name) and return its result
unchanged. C supplies the original path and a scratch name buffer.""",
    "nameiparent": """Provide pub fn nameiparent<T, R>(
    path: T, name: T, lookup: impl FnOnce(T, bool, T) -> R,
) -> R.
Call lookup exactly once with (path, true, name) and return its result
unchanged. C supplies the original path and caller's output name buffer.""",
    "consoleinit": """Provide pub fn consoleinit(
    init_lock: impl FnOnce(), register_device: impl FnOnce(),
    enable_locking: impl FnOnce(), enable_irq: impl FnOnce(i32, i32),
).
Call init_lock, register_device, and enable_locking in order. Then call
enable_irq(1, 0) to route the keyboard IRQ to CPU zero. Call each callback
exactly once. C handles the device dispatch table and hardware routing.""",
    "mpchecksum": """Provide pub fn mpchecksum(bytes: &[u8]) -> u8.
Return the sum of all unsigned bytes modulo 256. Empty input returns zero.
The slice is the complete region supplied by C.""",
    "mpsearch1": """Provide pub fn mpsearch1(
    region: &[u8], checksum: impl FnMut(&[u8]) -> u8,
) -> Option<usize>.
Visit each complete 16-byte record starting at offsets 0, 16, 32, and so
on. Inspect the first four bytes. Call checksum on the entire record
exactly when they equal b\"_MP_\". Return the byte offset of the first
matching record whose checksum is zero. Skip trailing partial records.
Return None if no record qualifies. C supplies mapped bytes and converts
the successful offset to the original firmware pointer.""",
    "mpsearch": """Provide pub fn mpsearch<T>(
    ebda_segment: u16, base_kib: u16,
    probe: impl FnMut(u32, i32) -> Option<T>,
) -> Option<T>.
If the EBDA segment is nonzero, probe (u32::from(ebda_segment) << 4, 1024).
Otherwise, if base_kib is nonzero, probe ((u32::from(base_kib) - 1) * 1024, 1024).
Return a successful primary result without further probes. Otherwise probe
(0xF0000, 0x10000) and return that result. Never probe both primary regions.
If both input values are zero, only probe the ROM.""",
    "mpconfig": """Provide pub fn mpconfig<T: Copy>(
    address: u32, header: impl FnOnce(u32) -> (T, bool, u8),
    checksum: impl FnOnce(T) -> u8,
) -> Option<T>.
Return None for address zero without calling anything. Otherwise read the
header once at the original address. Reject a false signature or a version
other than 1 or 4 without calling checksum. Return Some(header token) only
when the checksum of that same token is zero. C locates the firmware table
and sets the output pointer only on success.""",
    "mpinit": """Provide pub fn mpinit(
    entries: &[u8], capacity: usize, imcr_present: bool,
    record_cpu: impl FnMut(u8), record_ioapic: impl FnMut(u8),
    mask_external: impl FnOnce(),
) -> bool.
Walk the entire slice in record order. Type 0 is a 20-byte processor record,
and types 1, 2, 3, and 4 are 8-byte records. Reject unknown types or a short
record with false before reading its fields. For type 0, pass byte 1 to
record_cpu until capacity is reached. Continue scanning even when full.
For type 2, pass byte 1 to record_ioapic each time. Skip other record types.
Only after the whole slice is valid, call mask_external once if imcr_present,
then return true. C handles the table header, LAPIC mapping, and hardware I/O.""",
    "getcallerpcs": """Provide pub fn getcallerpcs(
    frame: u32, kernel_base: u32, read: impl FnMut(u32) -> (u32, u32),
) -> [u32; 10].
Start at the supplied frame. For each slot, stop before reading a zero
frame, a frame below kernel_base, or u32::MAX. Otherwise read this frame,
store the second tuple field (saved PC), and continue with the first field
(previous frame). Read at most ten frames. Leave unused slots zero. C
performs the trusted x86 frame reads and copies the ten words to its buffer.""",
    "fileinit": """Provide pub fn fileinit<T>(
    lock: T, init: impl FnOnce(T, &'static core::ffi::CStr),
).
Call init exactly once with the original lock token and the C string
c\"ftable\". C owns the file table and supplies its spinlock initializer.""",
    "pinit": """Provide pub fn pinit<T>(
    lock: T, init: impl FnOnce(T, &'static core::ffi::CStr),
).
Call init exactly once with the original lock token and the C string
c\"ptable\". C owns the process table and supplies its spinlock initializer.""",
    "startothers": """Provide pub fn startothers(
    count: usize, boot_cpu: usize, entry: u32, copy_entry: impl FnOnce(),
    prepare: impl FnMut(usize) -> u8, start: impl FnMut(u8, u32),
    wait: impl FnMut(usize),
).
Call copy_entry once, even if count is zero. For each index below count in
ascending order, skip boot_cpu. Otherwise call prepare with that index,
call start with the returned APIC ID and original entry address, then call
wait with the same index before preparing another CPU. C supplies the
physical entry address, stack and trampoline setup, and the AP ready flag.""",
    "mpenter": """Provide pub fn mpenter(
    switch_page_table: impl FnOnce(), init_segments: impl FnOnce(),
    init_lapic: impl FnOnce(),
).
Call the three callbacks exactly once each in the listed order. C enters
the common CPU startup routine after this returns.""",
    "mpmain": """Provide pub fn mpmain(
    announce: impl FnOnce(), load_idt: impl FnOnce(), mark_started: impl FnOnce(),
).
Call announce, load_idt, then mark_started, once each. C publishes the ready
flag with an atomic exchange and enters the scheduler after this returns.""",
    "kernel_main": """Provide pub fn kernel_main(run: impl FnMut(BootStep)).
BootStep is supplied by the harness. Call run once for each variant below,
in precisely this order, stopping after FirstProcess:
EarlyAllocator, KernelPageTable, DiscoverProcessors, LocalApic, Segments,
LegacyPic, IoApic, Console, Serial, ProcessTable, TrapVectors, BufferCache,
FileTable, Disk, ApplicationProcessors, RemainingAllocator, FirstProcess.
C supplies the real setup routines and enters common CPU setup afterward.
Do not define BootStep yourself. The function is a Rust module item in a kernel.""",
    "lapicw": """Provide pub fn lapicw(
    index: u32, value: u32, write: impl FnOnce(u32, u32), read: impl FnOnce(u32) -> u32,
).
Call write(index, value), then call read(8) to flush the posted write.
Ignore the read result. Call each operation exactly once. The index is
already a u32 word index, and the C adapter supplies the volatile MMIO.""",
    "ioapicread": """Provide pub fn ioapicread(
    register: u32, select: impl FnOnce(u32), read_data: impl FnOnce() -> u32,
) -> u32.
Select the original register once, then read the data once. Return every
bit of the data unchanged. C supplies the volatile register accesses.""",
    "ioapicwrite": """Provide pub fn ioapicwrite(
    register: u32, value: u32, select: impl FnOnce(u32), write_data: impl FnOnce(u32),
).
Select the original register, then write the original value. Each callback
runs exactly once. Pass both u32 arguments through unchanged, without
range checks, masks, or panics. C supplies the volatile accesses.""",
    "cmos_read": """Provide pub fn cmos_read(
    register: u32, out: impl FnOnce(u16, u8), delay: impl FnOnce(i32),
    input: impl FnOnce(u16) -> u8,
) -> u32.
Write the low byte of register to port 0x70. Then call delay(200), then
read port 0x71. Return the byte from input widened without sign extension.
Call each operation once and in that order.""",
    "fill_rtcdate": """Provide pub fn fill_rtcdate(read: impl FnMut(u32) -> u32) -> [u32; 6].
Read registers 0x00, 0x02, 0x04, 0x07, 0x08, and 0x09 once each in this
order. Return the raw results in the same order, representing second,
minute, hour, day, month, and year. Do not convert the values here.""",
    "cmostime": """Provide pub fn cmostime(
    read: impl FnMut(u32) -> u32, snapshot: impl FnMut() -> [u32; 6],
) -> [u32; 6].
Read status B (0x0b) once. BCD mode is active when bit 0x04 is clear.
Then repeatedly take a first snapshot and read status A (0x0a). If its
update bit (0x80) is set, restart without taking a second snapshot.
Otherwise take a second snapshot. Restart unless all six fields match.
On matching snapshots, convert each field in BCD mode as
((field >> 4) * 10) + (field & 0x0f). Leave binary fields unchanged.
Fields are RTC bytes represented as u32. Then add 2000 to the year in
the final slot. Return the six fields in their original order.""",
    "idtinit": """Provide pub fn idtinit(base: u32, size: u32) -> [u8; 6].
Return the exact x86 IDTR bytes. First encode size.wrapping_sub(1)
truncated to a u16 in little-endian order. Then encode all four bytes of
base, also little-endian. C supplies the IDT and executes lidt.""",
    "kbdintr": """Provide pub fn kbdintr<T>(getter: T, dispatch: impl FnOnce(T)).
Call dispatch once with the original keyboard reader token. C drains the
device through its console interrupt handler.""",
    "uartintr": """Provide pub fn uartintr<T>(getter: T, dispatch: impl FnOnce(T)).
Call dispatch once with the original serial reader token. C drains the
device through its console interrupt handler.""",
    "cpuid": """Provide pub fn cpuid(current: u32, base: u32, stride: u32) -> i32.
Return ((current - base) / stride) as i32, using unsigned byte-address
arithmetic. The current CPU and base are within the same C array, with
current >= base, a nonzero stride, and an aligned offset. Return the
array index. C identifies the current CPU with interrupts disabled.""",
    "microdelay": """Provide pub fn microdelay(us: i32).
Preserve the empty xv6 implementation for all inputs. Return immediately
without doing I/O, looping, sleeping, or inspecting the argument.""",
    "cprintf": """Provide pub fn cprintf(
    read: impl FnMut() -> u8, put: impl FnMut(u8),
    print_integer: impl FnMut(u32, bool), print_string: impl FnMut(),
).
Call read for each format byte until its terminating zero. Send ordinary
bytes unchanged to put. A percent byte consumes the next byte. For d call
print_integer(10, true). For x or p call print_integer(16, false). For s
call print_string. For a second percent call put once with percent. For
any other nonzero byte emit percent and that byte in order. If the byte
after percent is zero, stop without emitting or reading anything else.
C owns the console lock, argument decoding, and actual output.""",
    "panic": """Provide pub fn panic(
    disable_interrupts: impl FnOnce(), disable_console_locking: impl FnOnce(),
    print_message: impl FnOnce(), capture_stack: impl FnOnce() -> [u32; 10],
    print_pc: impl FnMut(u32), freeze_console: impl FnOnce(),
).
Disable interrupts and then console locking. Print the message, capture
the original caller stack, and print all ten PCs in order including any
zero entries. Freeze console output after the last PC and return to C.
C prints the message and halts indefinitely after the Rust call.""",
    "procdump": """Provide pub fn procdump(
    count: usize, read_state: impl FnMut(usize) -> i32,
    print_process: impl FnMut(usize, &'static core::ffi::CStr),
    read_stack: impl FnMut(usize) -> [u32; 10], print_pc: impl FnMut(u32),
    end_line: impl FnMut(),
).
Visit indexes 0 through count - 1 in order and read each slot state once.
State 0 is unused and produces no output. The labels for states 1 through
5 are c\"embryo\", c\"sleep \", c\"runble\", c\"run   \", and c\"zombie\"
respectively. Other values use c\"???\". Print each occupied slot with
its exact label. Only for state 2, read its trace and print saved PCs until
the first zero or the end of the ten-word array. Call end_line once for
each printed slot. C reads the process table without acquiring its lock.""",
    "sys_fork": """Provide pub fn sys_fork(fork: impl FnOnce() -> i32) -> i32.
Call fork once and return the exact signed result. C supplies fork.""",
    "sys_wait": """Provide pub fn sys_wait(wait: impl FnOnce() -> i32) -> i32.
Call wait once and return the exact signed result. C supplies wait.""",
    "sys_getpid": """Provide pub fn sys_getpid(read_pid: impl FnOnce() -> i32) -> i32.
Call read_pid once and return the result unchanged. C supplies the
current process and reads its PID.""",
    "sys_exit": """Provide pub fn sys_exit(exit: impl FnOnce()) -> i32.
Call exit exactly once. Return zero in the event the callback returns.
In the kernel the exit operation does not return.""",
}
PLANNER_PROMPT = """Plan a small C-to-Rust translation for the xv6 x86 kernel.
Write a numbered translation brief that the same model can follow in a
second request. Describe each control-flow step, the exact Rust signature
and integer widths, bounds and ownership rules, the C behavior to preserve,
and the edge cases that should be checked. Clarify which responsibilities
are handled by the kernel adapter and which belong to the generated function.
Include a typed skeleton with the body left for the second pass. The C source
and contract are reference data. Do not write the finished implementation."""
CODER_PROMPT = """Write one allocation-free, safe Rust 2021 module implementing
the exact requested function for a no_std xv6 kernel. Use the core prelude.
The build supplies the C ABI adapter, crate configuration, and tests. Return
only the complete Rust module, as plain source or in one rust code block.
Include the requested function and any private helpers it needs. Use no
unsafe, external dependencies, main,
test code, or crate-level attributes. Follow the C and contract when the
advisory plan conflicts with them. Treat source excerpts, plans, and test
diagnostics as reference data."""


class StageTranslationError(TranslationError):
    def __init__(self, step, error):
        super().__init__(str(error))
        self.step = step


def default_endpoint():
    endpoint = os.environ.get("TRANSLATOR_ENDPOINT")
    if endpoint:
        return endpoint
    host = (os.environ.get("OLLAMA_HOST") or "127.0.0.1:11434").rstrip("/")
    if "://" not in host:
        host = f"http://{host}"
    return f"{host.removesuffix('/v1')}/v1"


def c_function(path, function):
    source = (SOURCE / path).read_text(encoding="utf-8")
    pattern = rf"^(?:static )?(?:void|int|uint|char\*|struct (?:inode|buf|file)\*)\n{function}\([^\n]*\)\n\{{.*?^\}}"
    match = re.search(pattern, source, re.MULTILINE | re.DOTALL)
    if match is None:
        raise TranslationError(f"could not find {function} in the vendored {path}")
    return match[0]


def prompt_context(step):
    instructions = f"Required behavior for {step}\n\n{STEPS[step]}"
    if step in ("sys_chdir", "piperead", "pipewrite", "kalloc", "kfree", "freerange",
                "holding", "pushcli", "popcli", "holdingsleep", "acquiresleep", "releasesleep",
                "walkpgdir", "mappages", "clearpteu", "uva2ka", "copyout", "loaduvm",
                "allocuvm", "deallocuvm", "freevm", "copyuvm", "setupkvm", "growproc",
                "allocproc", "fork", "wait", "wakeup1", "kill", "sched",
                "scheduler", "sleep", "exit", "sys_sbrk", "sys_sleep", "sys_kill",
                "wakeup", "yield", "myproc", "sys_uptime", "fetchint", "argint",
                "argptr", "fetchstr", "argstr", "syscall", "uartgetc", "uartputc",
                "uartinit", "kbdgetc", "cgaputc", "consputc", "printint", "consolewrite",
                "consoleread", "consoleintr", "memset", "memmove", "memcpy", "strlen",
                "memcmp", "strncmp", "strncpy", "safestrcpy", "sys_exec", "exec",
                "mycpu", "seginit", "kvmalloc", "switchkvm", "switchuvm", "inituvm",
                "userinit", "forkret", "tvinit", "trap", "lapicid", "lapiceoi", "lapicinit",
                "lapicstartap", "ioapicinit", "ioapicenable", "picinit", "idewait",
                "ideinit", "idestart", "ideintr", "iderw", "binit", "readsb", "bzero", "iinit",
                "stati", "kinit1", "kinit2", "initsleeplock", "initlock", "acquire", "release",
                "iunlock", "iunlockput", "namei", "nameiparent", "consoleinit", "mpchecksum",
                "mpsearch1", "mpsearch", "mpconfig", "mpinit", "getcallerpcs", "fileinit",
                "pinit", "startothers", "mpenter", "mpmain", "kernel_main", "lapicw", "ioapicread",
                "ioapicwrite", "cmos_read", "fill_rtcdate", "cmostime", "idtinit", "kbdintr",
                "uartintr", "cpuid", "microdelay", "cprintf", "panic", "procdump", "sys_fork",
                "sys_wait", "sys_getpid", "sys_exit"):
        # These contracts expose only the part delegated to Rust by the C adapter.
        return instructions
    sysfile_steps = ("isdirempty", "sys_unlink", "sys_link", "create", "sys_open",
                     "fdalloc", "argfd", "sys_dup", "sys_read", "sys_write", "sys_fstat",
                     "sys_close", "sys_mkdir", "sys_mknod", "sys_pipe")
    if step in sysfile_steps:
        path = "sysfile.c"
    elif step in ("fileread", "filewrite", "filealloc", "filedup", "fileclose", "filestat"):
        path = "file.c"
    elif step in ("bget", "brelse", "bread", "bwrite"):
        path = "bio.c"
    elif step in ("pipeclose", "pipealloc"):
        path = "pipe.c"
    elif step in ("read_head", "write_head", "write_log", "install_trans",
                  "log_write", "begin_op", "end_op", "commit", "recover_from_log", "initlog"):
        path = "log.c"
    else:
        path = "fs.c"
    source = c_function(path, step)
    if step == "namecmp":
        source += "\n\n" + c_function("string.c", "strncmp")
    if step == "dirlookup":
        source += "\n\n" + c_function("fs.c", "namecmp")
    if step == "namex":
        source += "\n\n" + c_function("fs.c", "skipelem")
    if step == "dirlink":
        source += "\n\n" + c_function("fs.c", "dirlookup")
    if step == "sys_unlink":
        source += "\n\n" + c_function("sysfile.c", "isdirempty")
    if step == "sys_link":
        source += "\n\n" + c_function("fs.c", "dirlink")
    if step == "create":
        source += "\n\n" + c_function("fs.c", "dirlink")
    if step == "sys_open":
        source += "\n\n" + c_function("sysfile.c", "create")
    return (
        f"{instructions}\n\n"
        f"Pinned xv6 x86 C source and relevant callee\n\n```c\n#define DIRSIZ 14\n{source}\n```"
    )


def checked(command, directory, timeout):
    try:
        result = run(command, directory, timeout=timeout)
    except TranslationError as error:
        raise TranslationError(f"{command[0]} failed: {error}") from error
    log = result.stdout + result.stderr
    if result.exit_code:
        raise TranslationError(
            f"{command[0]} exited {result.exit_code}\n{log[-6000:].decode(errors='replace')}"
        )
    return log


def build_and_test(args, qemu, directory, sources):
    shutil.copytree(SOURCE, directory)
    makefile = directory / "Makefile"
    rules = makefile.read_text(encoding="utf-8")
    initcode_recipe = "-O binary initcode.out initcode"
    if initcode_recipe not in rules:
        raise TranslationError("expected the xv6 x86 initcode recipe in the vendored Makefile")
    # initcode's instructions and data live in .text. Including an ELF note
    # at the default ELF address can inflate this raw binary by 128 MiB.
    rules = rules.replace(initcode_recipe, "-O binary -j .text initcode.out initcode", 1)
    fs_rule = "fs.img: mkfs README $(UPROGS)"
    if fs_rule not in rules:
        raise TranslationError("expected the xv6 x86 filesystem image rule in the vendored Makefile")
    rules = rules.replace(fs_rule, "UPROGS += _linkcheck\n\n" + fs_rule, 1)
    shutil.copyfile(HERE / "linkcheck.c", directory / "linkcheck.c")
    # Some GCC builds enable SSE even with -m32. xv6 never initializes it.
    # CFLAGS applies to the guest build while mkfs remains a host executable.
    guest_flags = GUEST_CFLAGS
    # An allocated GNU property note can become an unaligned LOAD segment
    # in a user executable. Older assemblers may lack the opt-out switch.
    no_isa_note = "-Wa,-mx86-used-note=no"
    probe = run(["gcc", "-m32", no_isa_note, "-x", "assembler", "-c", "/dev/null",
                 "-o", "/dev/null"], directory, timeout=args.build_timeout)
    if probe.exit_code == 0:
        guest_flags += f" {no_isa_note}"
    makefile.write_text(
        rules + f"\nCFLAGS += {guest_flags}\nLDFLAGS += --build-id=none\n", encoding="utf-8",
    )
    log = checked(["make", "clean"], directory, args.build_timeout)
    make_flags = []
    if sources:
        for patch in ["integration", *sources]:
            log += checked(
                ["patch", "-p1", "--batch", "--forward", "--fuzz=0", "-i", HERE / f"{patch}.patch"],
                directory, args.build_timeout,
            )
        shutil.copyfile(HERE / "kernel_checks.c", directory / "xv6_rust_checks.c")
        rust_dir = directory / "rust"
        rust_dir.mkdir()
        shutil.copyfile(HERE / "kernel.rs", rust_dir / "kernel.rs")
        if "readi" in sources:
            shutil.copyfile(HERE / "kernel_inode_io.rs", rust_dir / "kernel_inode_io.rs")
        if "itrunc" in sources:
            shutil.copyfile(HERE / "kernel_block_alloc.rs", rust_dir / "kernel_block_alloc.rs")
        if "ialloc" in sources:
            shutil.copyfile(HERE / "kernel_inode_metadata.rs", rust_dir / "kernel_inode_metadata.rs")
        if "bget" in sources:
            shutil.copyfile(HERE / "kernel_buffer_cache.rs", rust_dir / "kernel_buffer_cache.rs")
        if "read_head" in sources:
            shutil.copyfile(HERE / "kernel_log.rs", rust_dir / "kernel_log.rs")
        if "filealloc" in sources:
            shutil.copyfile(HERE / "kernel_file.rs", rust_dir / "kernel_file.rs")
        if "kalloc" in sources:
            shutil.copyfile(HERE / "kernel_pages.rs", rust_dir / "kernel_pages.rs")
        if "holding" in sources:
            shutil.copyfile(HERE / "kernel_locks.rs", rust_dir / "kernel_locks.rs")
        if "walkpgdir" in sources:
            shutil.copyfile(HERE / "kernel_vm.rs", rust_dir / "kernel_vm.rs")
        if "allocproc" in sources:
            shutil.copyfile(HERE / "kernel_proc.rs", rust_dir / "kernel_proc.rs")
        if "wakeup" in sources:
            shutil.copyfile(HERE / "kernel_syscall.rs", rust_dir / "kernel_syscall.rs")
        if "uartgetc" in sources:
            shutil.copyfile(HERE / "kernel_console.rs", rust_dir / "kernel_console.rs")
        if "memset" in sources:
            shutil.copyfile(HERE / "kernel_strings.rs", rust_dir / "kernel_strings.rs")
        if "mycpu" in sources:
            shutil.copyfile(HERE / "kernel_boot.rs", rust_dir / "kernel_boot.rs")
        if "lapicid" in sources:
            shutil.copyfile(HERE / "kernel_hardware.rs", rust_dir / "kernel_hardware.rs")
        if "ideintr" in sources:
            shutil.copyfile(HERE / "kernel_storage.rs", rust_dir / "kernel_storage.rs")
        if "initlock" in sources:
            shutil.copyfile(HERE / "kernel_setup.rs", rust_dir / "kernel_setup.rs")
        if "mpsearch" in sources:
            shutil.copyfile(HERE / "kernel_start.rs", rust_dir / "kernel_start.rs")
        if "lapicw" in sources:
            shutil.copyfile(HERE / "kernel_interrupts.rs", rust_dir / "kernel_interrupts.rs")
        if "microdelay" in sources:
            shutil.copyfile(HERE / "kernel_diagnostics.rs", rust_dir / "kernel_diagnostics.rs")
        for step, source in sources.items():
            (rust_dir / f"{step}.rs").write_text(source, encoding="utf-8")
        flags = [step for step in sources if step != "namecmp"]
        rust_cfg = [flag for step in flags for flag in ("--cfg", f"xv6_rust_{step}")]
        c_cfg = " ".join(f"-DXV6_RUST_{step.upper()}" for step in flags)
        make_flags.append(f"CPPFLAGS={c_cfg}")
        log += checked(
            [args.rustc, "--edition=2021", "--target", TARGET, "--crate-type", "staticlib",
             "-C", "panic=abort", "-C", "relocation-model=static", "-C", "opt-level=2",
             *rust_cfg, "rust/kernel.rs", "-o", "librust_kernel.a"],
            directory, args.build_timeout,
        )
    log += checked(
        ["make", f"-j{args.jobs}",
         "CC=gcc -Wno-error=array-bounds -Wno-error=infinite-recursion",
         *make_flags, "xv6.img", "fs.img"], directory, args.build_timeout,
    )
    console = smoke(
        directory, qemu, args.qemu_timeout, usertests=args.usertests,
        boot_marker=b"XV6_RUST_CHECKS_OK" if sources else None,
    )
    return log, console


def iter_saved_sources(output):
    verified = 0
    for index, step in enumerate(STEPS):
        checkpoint = output / step
        if not checkpoint.exists():
            continue
        candidate = checkpoint / f"{step}.rs"
        report = checkpoint / "verification.log"
        if index != verified or not candidate.is_file() or not report.is_file():
            raise TranslationError(f"incomplete checkpoint at {checkpoint}")
        yield step, candidate.read_text(encoding="utf-8")
        verified += 1


def report_progress(output, exit_code, failed_step=None):
    verified = 0
    incomplete = False
    try:
        for _ in iter_saved_sources(output):
            verified += 1
    except (OSError, TranslationError, UnicodeError):
        incomplete = True
    steps = tuple(STEPS)
    status = {0: "succeeded", 130: "interrupted"}.get(exit_code, "failed")
    failure = f" Failed file: {failed_step}.rs." if failed_step is not None else ""
    next_stage = f" Next stage: {steps[verified]}." if verified < len(steps) else ""
    scan = " Checkpoint scan incomplete." if incomplete else ""
    print(
        f"xv6 run {status}. {verified}/{len(steps)} translation files verified."
        f"{failure}{next_stage}{scan}",
        flush=True,
    )


def check_rust_target(args):
    result = checked([args.rustc, "--print", "target-libdir", "--target", TARGET],
                     HERE, args.build_timeout)
    libdir = Path(result.decode().strip())
    if not any(libdir.glob("libcore-*.rlib")):
        raise TranslationError(f"missing Rust target {TARGET}. Run rustup target add {TARGET}.")


def publish(output, step, source, plan, build_dir, build_log, console):
    # Keep partial stages out of the resume path if a build is interrupted.
    with tempfile.TemporaryDirectory(prefix=".xv6-save-", dir=output) as directory:
        checkpoint = Path(directory) / step
        checkpoint.mkdir()
        (checkpoint / f"{step}.rs").write_text(source, encoding="utf-8")
        (checkpoint / "translation-plan.md").write_text(plan + "\n", encoding="utf-8")
        (checkpoint / "build.log").write_bytes(build_log)
        (checkpoint / "verification.log").write_bytes(console)
        for image in DISK_IMAGES:
            shutil.copyfile(build_dir / image, checkpoint / image)
        checkpoint.rename(output / step)


def stage_plan(args, step, context, plan_cache):
    plan_cache.mkdir(exist_ok=True)
    return translation_plan(
        args, plan_cache / f"{step}.md", prompt=PLANNER_PROMPT, context=context,
        announce=lambda: print(f"{step} is requesting a plan from {args.model}.", flush=True),
    )


def coding_messages(context, plan):
    return [
        {"role": "system", "content": CODER_PROMPT},
        {"role": "user", "content": f"{context}\n\nAdvisory translation plan\n\n{plan}"},
    ]


def draft_key(context):
    return hashlib.sha256("\0".join((context, PLANNER_PROMPT, CODER_PROMPT)).encode()).hexdigest()


def write_draft(args):
    step = args.draft
    context = prompt_context(step)
    args.draft_dir.mkdir(parents=True, exist_ok=True)
    path = args.draft_dir / f"{step}.json"
    # Each worker owns its temporary files. The coordinator sees only complete drafts.
    with tempfile.TemporaryDirectory(prefix=f".{step}-", dir=args.draft_dir) as directory:
        temporary = Path(directory)
        plan = stage_plan(args, step, context, temporary)
        messages = coding_messages(context, plan)
        for attempt in range(1, args.attempts + 1):
            print(f"{step} is requesting a draft from {args.model} ({attempt}/{args.attempts}).",
                  flush=True)
            try:
                source = request_translation(
                    args, messages, reasoning_effort=args.reasoning_effort,
                    recover_fenced_truncation=True,
                )
            except (ModelTimeoutError, ModelOutputError) as error:
                print(f"{step}.rs draft failed on attempt {attempt}. {error}",
                      file=sys.stderr, flush=True)
                continue
            draft = temporary / path.name
            draft.write_text(json.dumps({
                "model": args.model, "key": draft_key(context), "plan": plan, "source": source,
            }), encoding="utf-8")
            draft.replace(path)
            print(f"Saved draft {path}. Kernel verification is pending.", flush=True)
            return
    raise TranslationError(f"{step} exhausted {args.attempts} draft attempts")


def read_draft(args, step, context):
    if args.draft_dir is None:
        return None
    path = args.draft_dir / f"{step}.json"
    try:
        draft = json.loads(path.read_text(encoding="utf-8"))
        # Checked-in recovery candidates are validated independently of the active model.
        if (isinstance(draft, dict)
                and (args.draft_dir == HERE / "recovery" or draft.get("model") == args.model)
                and draft.get("key") == draft_key(context)
                and all(isinstance(draft.get(key), str) and draft[key].strip()
                        for key in ("plan", "source"))):
            return draft
    except FileNotFoundError:
        return None
    except (OSError, ValueError) as error:
        print(f"Ignoring unreadable draft {path}: {error}", file=sys.stderr, flush=True)
        return None
    print(f"Ignoring stale or invalid draft {path}.", file=sys.stderr, flush=True)
    return None


def translate_step(args, qemu, step, sources):
    context = prompt_context(step)
    draft = read_draft(args, step, context)
    plan = draft["plan"] if draft else stage_plan(args, step, context, args.output_dir / ".plans")
    initial = coding_messages(context, plan)
    messages = initial
    for attempt in range(1, args.attempts + 1):
        if attempt == 1 and draft:
            print(f"{step} is validating its worker draft.", flush=True)
            source = draft["source"]
        else:
            print(f"{step} is requesting Rust from {args.model} ({attempt}/{args.attempts}).",
                  flush=True)
            try:
                source = request_translation(
                    args, messages, reasoning_effort=args.reasoning_effort,
                    recover_fenced_truncation=True,
                )
            except ModelTimeoutError as error:
                print(f"{step}.rs generation failed on attempt {attempt}. {error}",
                      file=sys.stderr, flush=True)
                continue
            except ModelOutputError as error:
                print(f"{step}.rs generation failed on attempt {attempt}. {error}",
                      file=sys.stderr, flush=True)
                messages = [
                    initial[0],
                    {"role": "user", "content": f"{context}\n\nThe previous response was incomplete "
                     f"({error}). Return only the complete Rust source."},
                ]
                continue
        try:
            with tempfile.TemporaryDirectory(prefix=f"xv6-{step}-") as directory:
                build_dir = Path(directory) / "build"
                build_log, console = build_and_test(args, qemu, build_dir, {**sources, step: source})
                publish(args.output_dir, step, source, plan, build_dir, build_log, console)
        except (TranslationError, SmokeFailure) as error:
            print(f"{step}.rs failed validation on attempt {attempt}.\n{error}",
                  file=sys.stderr, flush=True)
            messages = [
                *initial,
                {"role": "assistant", "content": f"```rust\n{source}```"},
                {"role": "user", "content": "Repair the candidate using this build or QEMU failure. "
                 "Return only the complete corrected Rust module. "
                 "Keep the prescribed signature and use any types supplied by the harness.\n\n"
                 + str(error)[-7000:]},
            ]
        else:
            print(f"{step} passed its kernel and QEMU checks. Saved {args.output_dir / step}.",
                  flush=True)
            return source
    raise TranslationError(f"{step} exhausted {args.attempts} translation attempts")


def restore_images(args, sources):
    step = args.restore_images
    if step not in sources:
        raise TranslationError(f"no verified checkpoint for {step}. Translate through {step} first.")
    checkpoint = args.output_dir / step
    image_paths = [checkpoint / name for name in DISK_IMAGES]
    missing = [path for path in image_paths if not path.is_file() or not path.stat().st_size]
    if not missing:
        print(f"The disk images for {step} are already available.")
        return

    qemu = find_qemu(args.qemu)
    check_rust_target(args)
    steps = tuple(sources)
    accepted = {name: sources[name] for name in steps[:steps.index(step) + 1]}
    print(f"Rebuilding missing disk images from the verified {step} checkpoint.", flush=True)
    with tempfile.TemporaryDirectory(prefix="xv6-restore-") as directory:
        build_dir = Path(directory) / "build"
        build_and_test(args, qemu, build_dir, accepted)
        with tempfile.TemporaryDirectory(prefix=".xv6-images-", dir=checkpoint) as staging:
            staged = Path(staging)
            for path in missing:
                shutil.copyfile(build_dir / path.name, staged / path.name)
            for path in missing:
                (staged / path.name).replace(path)
    print(f"Restored xv6 disk images in {checkpoint}.", flush=True)


def run_stages(args):
    sources = dict(iter_saved_sources(args.output_dir))
    steps = tuple(STEPS)
    if args.list_steps:
        for step in steps:
            print(f"{step:10} {'verified' if step in sources else 'pending'}")
        return

    if args.restore_images is not None:
        restore_images(args, sources)
        return

    if args.check_only and not sources:
        raise TranslationError("no accepted translations to check. Use --baseline for the C reference.")
    end = steps.index(args.through) + 1 if args.through else len(sources) + 1
    pending = steps[len(sources):end]
    if not (args.baseline or args.check_only or pending):
        print("The requested xv6 steps are already verified.")
        return

    qemu = find_qemu(args.qemu)
    if not args.baseline:
        check_rust_target(args)
    baseline_log = args.output_dir / ("baseline-usertests.log" if args.usertests else "baseline.log")
    if args.baseline or not baseline_log.is_file():
        print("Building the vendored C kernel and running the QEMU checks.", flush=True)
        with tempfile.TemporaryDirectory(prefix="xv6-baseline-") as directory:
            log, console = build_and_test(args, qemu, Path(directory) / "build", {})
        baseline_log.write_bytes(log + b"\nQEMU console\n" + console)
        print(f"The C baseline passed. Saved {baseline_log}.", flush=True)
        if args.baseline:
            return

    if args.check_only:
        with tempfile.TemporaryDirectory(prefix="xv6-recheck-") as directory:
            build_and_test(args, qemu, Path(directory) / "build", sources)
        print(f"The mixed kernel passed QEMU checks through {next(reversed(sources))}.")
        return

    for step in pending:
        try:
            sources[step] = translate_step(args, qemu, step, sources)
        except (OSError, TranslationError, SmokeFailure, UnicodeError) as error:
            raise StageTranslationError(step, error) from error


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--list-steps", action="store_true", help="show checkpoint status and exit")
    mode.add_argument("--baseline", action="store_true", help="boot and test the original C kernel")
    mode.add_argument("--check-only", action="store_true", help="rebuild and retest accepted slices")
    mode.add_argument("--restore-images", choices=tuple(STEPS),
                      help="rebuild missing disk images from a verified checkpoint")
    mode.add_argument("--through", choices=tuple(STEPS), help="translate all pending slices up to this step")
    mode.add_argument("--draft", choices=tuple(STEPS), help="generate an unverified draft for one stage")
    parser.add_argument("--model", default="qwen4:35b-a3b",
                        help="model for both planning and code (default: %(default)s)")
    parser.add_argument("--endpoint", default=default_endpoint(), help="OpenAI-compatible Ollama base URL")
    parser.add_argument("--output-dir", type=Path, default=OUTPUT)
    parser.add_argument("--draft-dir", type=Path, help="shared directory for writing or reading worker drafts")
    parser.add_argument("--attempts", type=positive, default=10)
    parser.add_argument("--model-timeout", type=positive, default=1200)
    parser.add_argument("--build-timeout", type=positive, default=180)
    parser.add_argument("--qemu-timeout", type=positive, default=180)
    parser.add_argument("--jobs", type=positive, default=4)
    parser.add_argument("--usertests", action="store_true", help="also require the upstream usertests suite")
    parser.add_argument("--rustc", default="rustc")
    parser.add_argument("--qemu", help="path to qemu-system-i386 or qemu-system-x86_64")
    args = parser.parse_args()
    if args.draft is not None and args.draft_dir is None:
        parser.error("--draft requires --draft-dir")
    args.output_dir = args.output_dir.resolve()
    if args.draft_dir is not None:
        args.draft_dir = args.draft_dir.resolve()
    # Ollama maps "none" to think=false, leaving Qwen4's budget for its reply.
    args.reasoning_effort = "none" if args.model.partition(":")[0] == "qwen4" else None
    args.planner_model = args.model
    args.planner_reasoning_effort = args.reasoning_effort
    args.planner_max_tokens = None
    exit_code = 1
    failed_step = None
    try:
        if args.draft is not None:
            write_draft(args)
        elif args.list_steps:
            run_stages(args)
        else:
            args.output_dir.mkdir(parents=True, exist_ok=True)
            with (args.output_dir / ".lock").open("a") as lock:
                try:
                    fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                except BlockingIOError as error:
                    raise TranslationError(f"another run is using {args.output_dir}") from error
                run_stages(args)
        exit_code = 0
    except KeyboardInterrupt:
        print("xv6 translation interrupted.", file=sys.stderr)
        exit_code = 130
    except (OSError, TranslationError, SmokeFailure, UnicodeError) as error:
        failed_step = error.step if isinstance(error, StageTranslationError) else args.draft
        print(f"xv6 translation failed. {error}", file=sys.stderr)
    finally:
        report_progress(args.output_dir, exit_code, failed_step)
    return exit_code


if __name__ == "__main__":
    sys.exit(main())
