use core::ffi::{c_void, CStr};

use super::panic;

#[path = "readi.rs"]
#[forbid(unsafe_code)]
mod generated_readi;

#[cfg(xv6_rust_writei)]
#[forbid(unsafe_code)]
mod generated_writei {
    use super::transfer_inode_blocks;
    include!("writei.rs");
}

#[cfg(xv6_rust_bmap)]
#[path = "bmap.rs"]
#[forbid(unsafe_code)]
mod generated_bmap;

extern "C" {
    fn xv6_readi_block(inode: *mut c_void, dst: *mut u8, copied: u32, position: u32, length: u32);

    #[cfg(xv6_rust_writei)]
    fn xv6_writei_block(
        inode: *mut c_void,
        src: *const u8,
        copied: u32,
        position: u32,
        length: u32,
    );

    #[cfg(xv6_rust_writei)]
    fn xv6_writei_grow(inode: *mut c_void, end: u32);

    #[cfg(xv6_rust_bmap)]
    fn xv6_bmap_allocate(inode: *mut c_void) -> u32;

    #[cfg(xv6_rust_bmap)]
    fn xv6_bmap_inode_slot(inode: *mut c_void, slot: u32) -> u32;

    #[cfg(xv6_rust_bmap)]
    fn xv6_bmap_indirect_slot(inode: *mut c_void, slot: u32) -> u32;
}

pub(super) fn require(ok: bool, message: &CStr) {
    if !ok {
        // SAFETY: The message is a readable NUL-terminated string.
        unsafe { panic(message.as_ptr()) }
    }
}

// The write path needs a stable callback order even when a saved readi
// implementation uses its block helper only internally or omits it.
#[cfg(xv6_rust_writei)]
fn transfer_inode_blocks(
    offset: u32,
    count: u32,
    block_size: u32,
    mut transfer: impl FnMut(u32, u32),
) {
    require(block_size > 0, c"writei: block size must be positive");
    let mut available = block_size - offset % block_size;
    let mut copied = 0;
    while copied < count {
        let length = (count - copied).min(available);
        transfer(copied, length);
        copied += length;
        available = block_size;
    }
}

fn block_position(
    offset: u32,
    count: u32,
    limit: u32,
    block_size: u32,
    copied: u32,
    length: u32,
) -> u32 {
    let Some(position) = offset.checked_add(copied) else {
        unsafe { panic(c"inode transfer: offset and buffer position overflow".as_ptr()) }
    };
    require(
        length > 0
            && copied <= count
            && length <= count - copied
            && position <= limit
            && length <= limit - position
            && length <= block_size - position % block_size,
        c"inode transfer: transfer(buffer_offset, length) exceeds the buffer, inode, or block",
    );
    position
}

/// # Safety
/// The inode remains locked and dst is writable for count bytes. The caller
/// supplies the live inode size and the filesystem's positive block size.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_readi(
    inode: *mut c_void,
    dst: *mut u8,
    size: u32,
    offset: u32,
    count: u32,
    block_size: u32,
) -> i32 {
    generated_readi::readi(size, offset, count, block_size, |copied, length| {
        let position = block_position(offset, count, size, block_size, copied, length);
        // SAFETY: The C caller holds the inode lock and the checked range
        // lies within one filesystem block and the writable buffer.
        unsafe { xv6_readi_block(inode, dst, copied, position, length) }
    })
}

/// # Safety
/// The inode remains locked in a filesystem transaction and src is readable
/// for count bytes. The caller supplies the inode's size and filesystem limits.
#[cfg(xv6_rust_writei)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_writei(
    inode: *mut c_void,
    src: *const u8,
    size: u32,
    offset: u32,
    count: u32,
    block_size: u32,
    max_size: u32,
) -> i32 {
    generated_writei::writei(
        size,
        offset,
        count,
        block_size,
        max_size,
        |copied, length| {
            let position = block_position(offset, count, max_size, block_size, copied, length);
            // SAFETY: The C caller holds the inode lock and the checked range
            // lies within one filesystem block and the readable buffer.
            unsafe { xv6_writei_block(inode, src, copied, position, length) }
        },
        |end| {
            require(
                count > 0
                    && end > size
                    && end <= max_size
                    && offset.checked_add(count) == Some(end),
                c"writei: grow must receive the new inode size after a nonempty extending write",
            );
            // SAFETY: The original filesystem transaction and lock are active.
            unsafe { xv6_writei_grow(inode, end) }
        },
    )
}

/// # Safety
/// C holds the inode lock and any transaction needed to allocate disk blocks.
/// The slot counts describe the live inode and on-disk indirect table.
#[cfg(xv6_rust_bmap)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_bmap(
    inode: *mut c_void,
    logical: u32,
    direct_count: u32,
    indirect_count: u32,
) -> u32 {
    struct MappedBlock(u32);

    let mapped = generated_bmap::bmap(
        logical,
        direct_count,
        indirect_count,
        |slot| {
            require(
                slot == logical && slot < direct_count,
                c"bmap: direct callback must receive the direct logical block number",
            );
            // SAFETY: The inode is locked and slot is a valid direct index.
            MappedBlock(unsafe { xv6_bmap_inode_slot(inode, slot) })
        },
        |slot| {
            require(
                logical.checked_sub(direct_count) == Some(slot) && slot < indirect_count,
                c"bmap: indirect callback must receive the index relative to the indirect table",
            );
            // SAFETY: The inode is locked and slot is within the indirect table.
            MappedBlock(unsafe { xv6_bmap_indirect_slot(inode, slot) })
        },
    );
    match mapped {
        Some(block) => block.0,
        None => unsafe { panic(c"bmap: out of range".as_ptr()) },
    }
}

/// # Safety
/// The inode is locked and current comes from an inode slot or a locked
/// indirect buffer. The original transaction covers any new allocation.
#[cfg(xv6_rust_bmap)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_bmap_slot(inode: *mut c_void, current: u32) -> u32 {
    let mut allocated = None;
    let address = generated_bmap::bmap_slot(current, || {
        require(current == 0, c"bmap: allocate only for an empty slot");
        // SAFETY: The caller owns the lock and the allocation transaction.
        let address = unsafe { xv6_bmap_allocate(inode) };
        allocated = Some(address);
        address
    });
    let expected = if current == 0 {
        allocated
    } else {
        Some(current)
    };
    require(
        expected == Some(address),
        c"bmap: return the stored or newly allocated address",
    );
    address
}

fn no_transfer(_: u32, _: u32) {
    unsafe { panic(c"inode I/O check: unexpected block transfer".as_ptr()) }
}

#[no_mangle]
pub extern "C" fn xv6_rust_readi_test() {
    use generated_readi::readi;

    let mut calls = 0;
    let clipped = readi(13, 6, 10, 4, |copied, length| {
        require(
            [(0, 2), (2, 4), (6, 1)].get(calls) == Some(&(copied, length)),
            c"readi check: expected transfer(buffer_offset, length) calls (0,2), (2,4), (6,1)",
        );
        calls += 1;
    });
    require(
        clipped == 7 && calls == 3,
        c"readi check: clamp the read at EOF",
    );
    require(
        readi(13, 13, 2, 4, no_transfer) == 0,
        c"readi check: read at EOF returns zero",
    );
    require(
        readi(13, 14, 0, 4, no_transfer) == -1,
        c"readi check: reject an offset past EOF",
    );
    require(
        readi(13, 3, u32::MAX, 4, no_transfer) == -1,
        c"readi check: reject overflow before clipping",
    );
}

#[cfg(xv6_rust_writei)]
#[no_mangle]
pub extern "C" fn xv6_rust_writei_test() {
    use core::cell::Cell;
    use generated_writei::writei;

    let calls = Cell::new(0);
    let grew = Cell::new(false);
    let extended = writei(
        7,
        6,
        7,
        4,
        16,
        |copied, length| {
            let call = calls.get();
            require(
                [(0, 2), (2, 4), (6, 1)].get(call) == Some(&(copied, length)),
                c"writei check: expected transfer(buffer_offset, length) calls (0,2), (2,4), (6,1)",
            );
            calls.set(call + 1);
        },
        |end| {
            require(
                calls.get() == 3 && end == 13,
                c"writei check: grow to the end after transferring every block",
            );
            grew.set(true);
        },
    );
    require(
        extended == 7 && grew.get(),
        c"writei check: extending write must report seven bytes and grow",
    );

    let no_growth = |_| unsafe { panic(c"writei check: unexpected inode growth".as_ptr()) };
    let overwrite = writei(
        16,
        12,
        4,
        4,
        16,
        |copied, length| {
            require(
                copied == 0 && length == 4,
                c"writei check: overwrite exactly four bytes",
            );
        },
        no_growth,
    );
    require(
        overwrite == 4,
        c"writei check: allow a write ending at the exact size limit",
    );
    require(
        writei(16, 16, 0, 4, 16, no_transfer, no_growth) == 0,
        c"writei check: zero-byte write has no effects",
    );
    require(
        writei(16, 16, 1, 4, 16, no_transfer, no_growth) == -1,
        c"writei check: reject a write beyond the limit",
    );
    require(
        writei(7, 8, 1, 4, 16, no_transfer, no_growth) == -1,
        c"writei check: reject a write past EOF",
    );
    require(
        writei(16, 1, u32::MAX, 4, 16, no_transfer, no_growth) == -1,
        c"writei check: reject unsigned overflow",
    );
}

#[cfg(xv6_rust_bmap)]
#[no_mangle]
pub extern "C" fn xv6_rust_bmap_test() {
    use generated_bmap::{bmap, bmap_slot};

    let no_lookup =
        |_| -> u32 { unsafe { panic(c"bmap check: unexpected mapping callback".as_ptr()) } };
    require(
        bmap(11, 12, 128, |slot| slot + 100, no_lookup) == Some(111),
        c"bmap check: block 11 maps to direct slot 11",
    );
    require(
        bmap(12, 12, 128, no_lookup, |slot| slot + 200) == Some(200),
        c"bmap check: block 12 maps to indirect slot 0",
    );
    require(
        bmap(139, 12, 128, no_lookup, |slot| slot + 200) == Some(327),
        c"bmap check: block 139 maps to indirect slot 127",
    );
    require(
        bmap(140, 12, 128, no_lookup, no_lookup).is_none()
            && bmap(u32::MAX, 12, 128, no_lookup, no_lookup).is_none(),
        c"bmap check: out-of-range blocks return None without callbacks",
    );

    let mut new_block = false;
    let allocated = bmap_slot(0, || {
        new_block = true;
        301
    });
    let reused = bmap_slot(301, || unsafe {
        panic(c"bmap check: allocated for an occupied slot".as_ptr())
    });
    require(
        new_block && allocated == 301 && reused == 301,
        c"bmap check: allocate an empty slot and reuse an occupied slot",
    );
}
