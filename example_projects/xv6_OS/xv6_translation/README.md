# xv6 x86 translation

The [original_xv6_86 source tree](../original_xv6_86/) contains the full tracked snapshot of
[MIT's xv6-public at eeb7b41](https://github.com/mit-pdos/xv6-public/tree/eeb7b415dbcb12cc362d0783e41c3d1f44066b17),
including its license, build files, kernel, boot code, and user programs.

## Run on a worker with Ollama

Use Python 3.9 or later, GNU Make, GCC and binutils with 32-bit x86 support,
Perl, patch, a recent Rust compiler, and QEMU x86. The runner uses QEMU
software emulation. If QEMU or Rust is installed outside PATH, pass
`--qemu /path/to/qemu-system-i386` or `--rustc /path/to/rustc`.

With Ollama 0.40.21 or newer running on the worker, run these from the repository root.

```bash
ollama pull qwen4:35b-a3b
rustup target add i586-unknown-linux-gnu

./example_projects/xv6_OS/translate-xv6.sh --list-steps
./example_projects/xv6_OS/translate-xv6.sh
```

The runner uses `qwen4:35b-a3b` for both planning and Rust generation and
disables Qwen4's thinking mode to leave the token budget for the reply.
It takes the server URL from `TRANSLATOR_ENDPOINT` or `OLLAMA_HOST`, with an
explicit override available as `--endpoint http://127.0.0.1:11434/v1`.
Use `--model` to set both stages to a different local tag. The default is
ten Rust attempts per step with a 20-minute timeout per model request.

## Boot the saved kernel

The repository includes all 188 verified checkpoints through `sys_exit`.
From the repository root, launch the saved kernel with QEMU on `PATH`:

```bash
./example_projects/xv6_OS/boot-xv6.sh
```

Pass a QEMU executable or wrapper as the first argument when it is installed
outside `PATH`.

If a disk image is missing, the launcher rebuilds and tests the verified
`sys_exit` checkpoint using the local C and Rust build tools. This uses the
saved Rust sources without sending model requests. The launcher disables
networking and keeps guest disk writes temporary. Press **Ctrl+A**, then
**X**, to exit QEMU.

To restore missing images without opening an interactive QEMU console, run:

```bash
./example_projects/xv6_OS/translate-xv6.sh --restore-images sys_exit
```

## Carry over local checkpoints

On a worker that used the previous layout, copy its local checkpoint files
into the new directory once the active translation has finished. Git moves
tracked sources and logs. The saved disk images stay on the worker.

```bash
old=example_projects/generated/xv6_86
new=example_projects/xv6_OS/generated
if [[ -d "$old" ]]; then
  cp -an -- "$old/." "$new/"
fi
```

Existing files in the new directory take precedence during the copy.

## Use multiple GPU workers

Use the same checkout revision and model tag on each worker. Run Ollama
on each GPU node and give each extra worker a different pending stage.
From the shared repository checkout, run one command per extra worker.

```bash
# Worker 1
./example_projects/xv6_OS/translate-xv6.sh --draft filedup \
  --draft-dir "$PWD/example_projects/xv6_OS/drafts"

# Worker 2
./example_projects/xv6_OS/translate-xv6.sh --draft fileclose \
  --draft-dir "$PWD/example_projects/xv6_OS/drafts"
```

A draft contains a plan and an unverified Rust candidate. Draft workers
use their own model endpoints and need no QEMU or Rust installation.
They publish drafts atomically to the shared directory. The main worker
can translate earlier stages while the draft workers are running.

```bash
./example_projects/xv6_OS/translate-xv6.sh --qemu "$qemu" \
  --draft-dir "$PWD/example_projects/xv6_OS/drafts" \
  --through fileclose --usertests
```

The main worker uses ready drafts as first attempts and validates each
with the preceding accepted stages. It generates locally when a draft
is missing or stale and requests a repair if validation fails. Run one
coordinator per output directory.

For faster iteration, omit `--usertests` during generation to keep the
focused kernel and QEMU checks for each candidate. Then run
`--check-only --usertests` to require the full suite on the combined
kernel. `--jobs` controls local Make parallelism.

## Resume a stalled translation

If translation stalls at `kbdgetc.rs`, `consputc.rs`, `consoleintr.rs`,
`trap.rs`, `lapicinit.rs`, `ioapicenable.rs`, `iderw.rs`, `mpsearch.rs`, or
`ioapicwrite.rs`, use the checked-in recovery candidates from the same
worker. Set `--through` to the last stage you want to run.

```bash
./example_projects/xv6_OS/translate-xv6.sh --qemu "$qemu" \
  --draft-dir example_projects/xv6_OS/xv6_translation/recovery \
  --through ioapicwrite --usertests
```

The runner resumes from the existing checkpoints, builds and tests each
pending recovery candidate before saving it, and asks the selected Ollama
model for the remaining stages. Checked-in recovery candidates work with
any selected model, and worker drafts still require a matching model tag.

## Steps and verification

1. **namecmp** compares xv6's 14-byte names.
2. **skipelem** extracts the next path component.
3. **dirlookup** scans entries from a locked directory and reports the first match.
4. **namex** resolves a path one component at a time and can return its parent
   directory. Rust drives traversal using `skipelem` and `dirlookup`. The C
   adapter selects the starting inode and handles locks and references.
5. **dirlink** rejects duplicate directory entries, selects the first free
   slot or the append offset, and encodes the directory entry. The C adapter
   retains the directory lock, filesystem transaction, and disk writes.
6. **isdirempty** checks whether a directory can be removed by scanning for
   live entries after `.` and `..`. C holds the inode lock and handles I/O
   and the enclosing unlink transaction.
7. **sys_unlink** validates the final path component and the locked target
   before authorizing removal. C clears the entry, updates inode link counts,
   and releases references and locks.
8. **sys_link** reserves a source link, attempts insertion, and rolls back
   the source link count if insertion fails. C supplies the inode operations
   and manages the transaction.
9. **create** decides when to reuse an existing file and orders allocation,
   directory initialization, and publication of a new name.
10. **sys_open** selects lookup or creation, checks directory open modes,
    and determines descriptor permissions. C manages the descriptor table,
    lock release, and cleanup on failure.
11. **fileread** dispatches pipe and inode reads and advances the shared inode
    offset after a successful transfer. C holds the inode lock during the read.
12. **filewrite** dispatches pipe writes and divides inode writes into bounded
    log transactions. C handles the I/O, locks, and transaction boundaries.
13. **readi** validates the read range, clips at EOF, and schedules transfers
    within filesystem blocks. C handles device reads and buffer-cache access.
14. **writei** validates the file-size limit, uses the harness's block
    traversal, and requests inode growth after the copy. C logs blocks and
    inode updates.
15. **bmap** selects direct or indirect inode slots and decides when to
    allocate a disk block or reuse an existing address. C owns the allocator,
    buffer-cache access, and indirect-table log writes.
16. **itrunc** visits occupied direct and indirect slots in order. C frees
    their blocks and the indirect table, clears the inode's addresses, and
    persists size zero.
17. **bfree** clears the selected allocation bit and detects an already-free
    block. C holds the bitmap buffer lock and logs the updated byte.
18. **balloc** walks bitmap blocks and selects the first available bit. C
    marks the bit while locked, logs the bitmap, and zeros the allocated block.
19. **ialloc** selects the first free nonzero inode and initializes its
    disk record. C manages the locked buffer, log update, and inode reference.
20. **iupdate** encodes inode metadata and all 13 block addresses in the
    xv6 disk format. C owns the locks and logs the record update.
21. **ilock** decides when cached metadata needs a reload and decodes the
    disk inode. C acquires the inode lock and manages the disk buffer.
22. **iget** finds a live inode by device and number or selects the first
    free cache slot. C holds the cache lock and updates reference counts.
23. **idup** increments the live inode reference count under the cache lock.
24. **iput** decides when the last reference to an unlinked inode can
    reclaim it, then decrements the current reference count. C keeps the
    original lock order and handles reclamation in the caller's transaction.
25. **bget** prefers a device-and-block cache hit or selects the least
    recently used clean buffer with zero references. C owns the locks and
    updates the selected buffer.
26. **brelse** decrements the buffer reference count and selects when to
    promote it. C releases the sleep lock and manages the LRU list under
    the cache spin lock.
27. **bread** submits an IDE transfer when the locked buffer is invalid.
28. **bwrite** checks that the buffer is locked and sets the dirty flag before
    C submits the synchronous IDE write.
29. **read_head** decodes the transaction count and active block numbers
    from the on-disk log header. C also checks the filesystem's log capacity.
30. **write_head** encodes the count and active block numbers while preserving
    inactive bytes. C synchronously writes the header at the commit point.
31. **write_log** schedules a copy from each active home block to its journal
    slot in header order. C locks, copies, and writes the buffers.
32. **install_trans** schedules those journal blocks back to their home
    addresses in order. C applies each copy and clears the header separately.
33. **log_write** reuses a matching journal entry or appends a new block
    number and sets the buffer's dirty flag. C holds the journal lock and
    applies the update to the header and buffer.
34. **begin_op** admits an operation if no commit is in progress and the
    journal can reserve space for all outstanding operations. C owns the
    lock and retries admission after waking.
35. **end_op** decrements the outstanding count and selects when the last
    operation must commit. C manages the commit flag, lock, and wakeups.
36. **commit** orders the writes that publish, apply, and clear a durable
    transaction. An empty transaction needs no disk operations.
37. **recover_from_log** reads the committed header, replays its blocks,
    and clears the on-disk header in order.
38. **initlog** checks that the journal header fits within a disk block and
    orders lock initialization, superblock setup, and recovery.
39. **filealloc** selects the first free entry in the system file table.
    C holds the table lock and claims the slot.
40. **filedup** increments a live file reference. C holds the table lock
    and keeps the same file handle.
41. **fileclose** decrements the reference count and selects last-close
    cleanup. C releases the table lock before closing the pipe or
    dropping the inode reference.
42. **filestat** allows metadata reads for inode-backed files. C acquires
    the inode lock and fills the caller's stat buffer.
43. **fdalloc** selects the first empty descriptor in the current process.
    C installs the file reference in the selected slot.
44. **argfd** accepts an in-range descriptor only if its slot is occupied.
    C fetches the system call argument and fills the optional outputs.
45. **sys_dup** allocates a new descriptor before retaining the file.
    If allocation fails, the original reference count stays unchanged.
46. **sys_read** checks the file descriptor, count, and exact user buffer
    span in order. C performs the read after validation.
47. **sys_write** checks the same arguments before C starts the write.
48. **sys_fstat** checks the descriptor and uses the C stat record size
    to validate the metadata output buffer.
49. **sys_close** detaches the resolved descriptor. C drops the file
    reference after the descriptor is detached.
50. **sys_mkdir** validates the path and prepares the directory inode
    request. C owns the filesystem transaction.
51. **sys_mknod** checks the path and both device numbers in order and
    narrows the numbers to the on-disk signed width.
52. **sys_chdir** accepts only a directory inode. C owns the inode locks
    and releases the previous working-directory reference.
53. **sys_pipe** allocates both descriptors in order. C rolls back any
    descriptor and file allocations on failure.
54. **pipeclose** closes the selected end and decides when both ends are
    closed. C wakes the opposite end and frees the pipe after unlocking.
55. **pipealloc** orders the two file allocations and the pipe buffer
    allocation. C initializes the pipe and releases partial allocations.
56. **piperead** decides when to wait and limits reads to available bytes,
    including when the ring counters wrap. C copies bytes and wakes writers.
57. **pipewrite** limits each batch to free ring space. C copies bytes,
    waits for space, and wakes readers.
58. **kalloc** selects the free-list head and its successor. C handles
    locking and the Rust adapter updates the intrusive list.
59. **kfree** validates page alignment and the kernel and physical memory
    bounds before C fills the page and puts it back on the free list.
60. **freerange** finds the aligned whole pages in an exclusive range.
    C frees those pages in address order during allocator initialization.
61. **holding** checks spinlock ownership without looking up the CPU
    when the lock is clear. C brackets the check with interrupt masking.
62. **pushcli** increments the interrupt-disable depth and saves the
    previous interrupt mask at the outermost disable.
63. **popcli** checks for underflow and restores interrupts only at the
    final pop when they were previously enabled. C issues the CPU instructions.
64. **holdingsleep** checks the process owner only when the sleep lock
    is held.
65. **acquiresleep** decides when a waiter can claim the lock and supplies
    the owning PID. C handles sleeping and retrying.
66. **releasesleep** clears the lock and PID. C wakes the waiters before
    releasing the internal spinlock.
67. **walkpgdir** extracts the page directory and table indexes from a
    virtual address. C looks up and allocates page tables.
68. **mappages** calculates the first and inclusive last page of a
    mapping with 32-bit address arithmetic. C installs the entries.
69. **clearpteu** clears the user-access bit and preserves the rest of
    the page-table entry.
70. **uva2ka** checks presence and user access before returning a physical
    page base. C treats a missing table as unmapped.
71. **copyout** calculates a copy chunk within the current page. C looks
    up the destination mapping and copies the bytes.
72. **loaduvm** checks segment alignment and splits the size into
    full pages and trailing bytes. C reads file data into those pages.
73. **allocuvm** checks the user address limit and selects the aligned
    growth range. C allocates and maps pages and rolls back on failure.
74. **deallocuvm** advances one page at a time or skips an absent 4 MiB
    page table. C clears and frees present pages in the requested range.
75. **freevm** selects the physical address of each present page table.
    C releases the user pages, page tables, and page directory.
76. **copyuvm** extracts the physical address and flags of a present
    source page. C allocates and copies each page for the child.
77. **setupkvm** schedules kernel mappings in order and stops after a
    failed mapping. C owns the directory and cleans it up on failure.
78. **growproc** chooses the resize direction and computes the new size.
    C applies that resize and switches to the updated page table.
79. **allocproc** selects the first unused process-table slot. C reserves
    the slot and initializes the process and kernel stack.
80. **fork** orders child allocation and copying the address space.
    C copies the remaining state, publishes the child, and handles cleanup.
81. **wait** chooses the first exited child to reap, or decides whether
    to wait for a live child or return an error.
82. **wakeup1** visits the process table and schedules matching sleepers
    to become runnable under the process-table lock.
83. **kill** selects the first matching PID and determines whether that
    process needs to be woken.
84. **sched** checks lock ownership, lock depth, process state, and the
    interrupt flag in order. C handles panics and the context switch.
85. **scheduler** finds the first runnable slot at or after the current
    scan position. C switches context and resumes at the next slot.
86. **sleep** checks that a process and lock exist and determines when
    to exchange locks. C puts the process to sleep and restores its lock.
87. **exit** identifies children that must be passed to init and decides
    when init needs a wakeup.
88. **sys_sbrk** fetches the delta and captures the old break before
    resizing. It returns the old break on success.
89. **sys_sleep** decides whether to keep waiting using unsigned tick
    arithmetic, including when the clock counter wraps.
90. **sys_kill** validates the PID argument and forwards it unchanged
    to the kernel kill operation.
91. **wakeup** holds the process-table lock while waking the channel.
92. **yield** marks the current process runnable and schedules it before
    releasing the process-table lock.
93. **myproc** reads the current CPU's process with interrupts disabled
    and restores the previous interrupt state before returning it.
94. **sys_uptime** reads the tick count under its lock and returns the
    original 32 bits as a signed syscall result.
95. **fetchint** checks that all four bytes of a user integer fit in the
    address space. C performs the read and stores the result.
96. **argint** calculates the stack address of the requested argument,
    skipping the saved return address.
97. **argptr** validates the user pointer and requested length against
    the process address space.
98. **fetchstr** publishes the start of the string and reads until the
    first NUL or the end of the process address space.
99. **argstr** fetches the string only after successfully reading the
    argument and forwards its address unchanged.
100. **syscall** selects a populated dispatch slot for an in-range syscall
     number. C invokes the handler and updates the trap frame.
101. **uartgetc** reads a serial byte only if the UART reports data ready.
102. **uartputc** polls for transmit readiness with the original retry limit
     and writes the byte even if the limit is reached.
103. **uartinit** programs the serial registers and detects an absent UART.
     C acknowledges pending interrupts and enables the IRQ.
104. **kbdgetc** decodes key presses and releases, extended keys, and
     modifier state using the original keyboard tables.
105. **cgaputc** calculates the new cursor position and optional glyph.
     C writes video memory, scrolls, and sets the hardware cursor.
106. **consputc** routes characters to serial and display, including the
     serial erase sequence for backspace.
107. **printint** formats signed and unsigned decimal and hexadecimal
     values with lowercase digits and no allocation.
108. **consolewrite** emits each byte as unsigned while C holds the
     console lock and manages the inode lock.
109. **consoleread** copies bytes through newline, preserves EOF after a
     partial read, and propagates killed reads.
110. **consoleintr** decides when to edit or commit input, wake a reader,
     and request a process listing. C updates the buffer under its lock.
111. **memset** selects the aligned word-fill path and repeats the low byte
     across each word. C still performs the stores.
112. **memmove** selects the copy direction for overlapping ranges. C moves
     the bytes and returns the original destination.
113. **memcpy** forwards the copy to `memmove`, preserving xv6's overlap
     behavior and return value.
114. **strlen** scans through the first NUL and returns its byte offset.
115. **memcmp** returns the exact difference at the first unequal pair of
     unsigned bytes, including in data that contains NULs.
116. **strncmp** compares unsigned bytes up to the limit or an equal NUL.
117. **strncpy** copies a bounded string and fills the remaining space with
     zeros after encountering the first NUL.
118. **safestrcpy** reserves room for a final NUL and preserves xv6's
     extra terminator when the source ends early.
119. **sys_exec** scans the user argument vector through its first null
     pointer. C fetches each string and invokes `exec` on success.
120. **exec** skips non-loadable ELF headers and rejects inconsistent
     segment sizes or an overflowing virtual end address.
121. **mycpu** finds the first CPU with the current APIC ID. C checks
     interrupt state and reads the hardware ID.
122. **seginit** selects the kernel and user segment types and privilege
     levels. C encodes and loads the GDT.
123. **kvmalloc** orders allocation, installation, and activation of the
     scheduler's kernel page directory.
124. **switchkvm** calculates the physical kernel page-directory address
     that C writes to CR3.
125. **switchuvm** checks the process, stack, and page directory in order,
     then computes the values for the TSS stack and CR3.
126. **inituvm** checks the bootstrap image size and orders allocation,
     clearing, mapping, and copying the initial user page.
127. **userinit** constructs the initial selectors, flags, and stack and
     instruction pointers for the first user process.
128. **forkret** releases the scheduler lock before running the one-time
     inode and log initialization in process context.
129. **tvinit** initializes the kernel interrupt gates and overwrites the
     syscall slot with a user-accessible trap gate.
130. **trap** checks for a killed user process before and after possible
     timer preemption. C handles trap dispatch, yielding, and exit.
131. **lapicid** extracts the unsigned APIC ID when the local controller
     is present.
132. **lapiceoi** acknowledges an interrupt only when the local APIC
     is present.
133. **lapicinit** schedules local APIC register writes and polls for
     delivery before enabling its interrupts.
134. **lapicstartap** sends INIT and the pair of startup interrupts to
     another CPU. C sets the warm reset vector first.
135. **ioapicinit** masks and clears each I/O APIC redirection entry.
136. **ioapicenable** encodes the interrupt vector and destination in
     the redirection register pair.
137. **picinit** masks the master and slave legacy interrupt controllers.
138. **idewait** polls until ready and checks error bits in the final
     status when requested.
139. **ideinit** probes the second disk and restores selection to disk zero.
140. **idestart** validates the disk request and encodes its sector,
     drive, and command. C performs the register writes and byte transfer.
141. **ideintr** completes the active request, reads data when needed and
     ready, then starts the next queued request. C holds the IDE lock.
142. **iderw** validates the buffer lock, buffer flags, and requested disk.
     C handles queueing, waiting, and diagnostics.
143. **binit** initializes the cache before linking and initializing each
     buffer in order.
144. **readsb** decodes the seven on-disk little-endian superblock fields.
     C obtains and releases the locked buffer.
145. **bzero** loads, clears, logs, and releases a disk block in order.
146. **iinit** initializes the inode-cache lock and each inode sleep lock
     before reading the superblock.
147. **stati** prepares the inode metadata fields for the stat result. C
     writes them at the caller's original buffer alignment.
148. **kinit1** initializes the allocator lock, disables allocator locking,
     and adds the early mapped pages.
149. **kinit2** adds the remaining pages before enabling allocator locking.
150. **initsleeplock** initializes the inner spinlock and then assigns the
     name and clears the owner state.
151. **initlock** preserves the lock name and clears the locked and owner fields.
152. **acquire** disables interrupts, checks ownership, and spins until the
     atomic exchange succeeds. C supplies the memory barrier and records the caller.
153. **release** checks ownership, clears debug state, then orders the memory
     barrier, atomic unlock, and interrupt restoration.
154. **iunlock** checks the inode pointer, lock ownership, and reference count
     before releasing the inode lock.
155. **iunlockput** releases the inode lock before dropping its reference.
156. **namei** invokes the existing path walk in leaf mode with a scratch buffer.
157. **nameiparent** invokes the path walk in parent mode with the caller's buffer.
158. **consoleinit** sets up the console lock, registers the device, and enables
     console locking before routing keyboard interrupts.
159. **mpchecksum** computes the byte checksum used by the C MP-table parser.
160. **mpsearch1** scans complete aligned firmware records and returns the
     first MP floating pointer with a valid signature and checksum.
161. **mpsearch** selects the first firmware region and falls back to ROM.
162. **mpconfig** checks the table address, signature, version, and checksum.
163. **mpinit** walks complete MP configuration records, records CPU and
     I/O APIC IDs, and enables legacy interrupt masking when advertised.
164. **getcallerpcs** follows the x86 frame chain, records up to ten saved
     program counters, and zero-fills the unused slots.
165. **fileinit** initializes the file table spinlock with its original name.
166. **pinit** initializes the process table spinlock with its original name.
167. **startothers** copies the boot trampoline and starts and waits for
     each application processor before reusing the trampoline.
168. **mpenter** orders the application processor's early setup.
169. **mpmain** loads the interrupt descriptor table before publishing
     CPU readiness.
170. **kernel_main** orders bootstrap processor initialization through
     creation of the first user process.
171. **lapicw** writes the local APIC register and reads its ID to flush
     the write.
172. **ioapicread** selects a register before reading its data word.
173. **ioapicwrite** selects a register before writing its data word.
174. **cmos_read** selects the CMOS register, delays, and reads its byte.
175. **fill_rtcdate** reads the six clock fields in register order.
176. **cmostime** waits for matching clock snapshots and normalizes binary
     and BCD date values.
177. **idtinit** encodes the x86 IDTR limit and base for `lidt`.
178. **kbdintr** passes the keyboard input reader to the console handler.
179. **uartintr** passes the serial input reader to the console handler.
180. **cpuid** converts the current CPU's address to its array index.
181. **microdelay** preserves xv6's no-op delay stub.
182. **cprintf** parses the console's format bytes while C reads the
     variadic arguments and holds the console lock.
183. **panic** orders emergency output and prints the original stack trace.
     C supplies the stack frame and halts after printing.
184. **procdump** reads each process state once, selects the original label,
     and prints saved PCs for sleeping processes without locking the table.
185. **sys_fork** returns the fork operation's result.
186. **sys_wait** returns the wait operation's result.
187. **sys_getpid** returns the current process ID.
188. **sys_exit** invokes the kernel's process exit operation.

For stages 36–38, Rust returns the action sequence and C
executes it using the existing kernel I/O and locks.

The first run builds and boots the original C kernel. In the temporary build,
the runner targets i586 for guest C code, suppresses generated ELF notes,
and extracts the init stub from its `.text` section. This keeps linker
metadata out of the raw boot image and prevents extra user program segments.
For each candidate, the runner builds a mixed kernel in a temporary directory. The
generated functions compile as safe `no_std` Rust. Fixed adapters preserve
the C ABI, and the directory adapter leaves inode operations in C. QEMU
must pass focused kernel checks and start a shell. The shell checks create
nested directories and a file, read the file using a relative path after
changing directories, and reject missing entries and non-directory path
components. They also verify that a hard link appends, a duplicate is
rejected, and a replacement reuses an earlier slot by checking directory
order. Removal must fail while a live entry remains after a free slot and
succeed once all entries are cleared. A guest test checks inode link counts,
rollback after duplicate links and missing destination parents, rejection
of `.` and `..`, and access to an open file after its last name is removed.
It also checks inode reuse, open permissions, and recovery after filling the
descriptor table, including a create that takes effect before open fails.
The guest also checks duplication at the descriptor limit, reuse after
closing a slot, invalid source descriptors, and pipe metadata rejection.
With one descriptor free, it repeats failed pipe creation and checks
that the descriptor and pipe resources can be used afterward.
The I/O checks verify pipe routing, duplicate descriptors sharing an offset,
and the contents of an unaligned write spanning multiple log transactions.
They also check EOF clipping, writes at the maximum file size, and retention
of an earlier logged chunk when the next chunk exceeds the size limit.
An overwrite across the direct-to-indirect boundary checks block reuse,
preservation of neighboring bytes, and the unchanged file size.
The reclamation test repeatedly allocates and closes unlinked maximum-size
files, writing more data in total than the filesystem can hold at one time.
The inode checks verify metadata after reopening and the fresh link count
and size of a reused inode.
The inode cache check creates more persistent files than cache slots and
verifies data and metadata through a surviving open reference after unlink.
A fork test checks that a child retains its inherited working directory
after unlink and that the inode becomes reusable after the child exits.
The buffer cache check validates a reader's data while another process
writes a file larger than the cache. It then reloads the committed bytes
after reading a different file that spans more blocks than the cache holds.
The kernel checks exercise the exact journal header bytes, empty headers,
count validation, source and destination order for journal writes and
replay, duplicate entries and dirty flags, reservation capacity,
the ordering of commit, recovery, and initialization, file table reference
counts, descriptor lookup and allocation, duplication order, the
short-circuit order and exact buffer sizes for syscall argument checks,
device number conversion, pipe lifecycle and counter wraparound, and
free-list and physical page boundary decisions, interrupt nesting, and
spinlock and sleep-lock ownership, page indexes and permissions, and
page boundary calculations, sparse page-table traversal, address-space
copy and cleanup decisions, kernel mapping order, and process
selection, wakeup, lock exchange, scheduler preconditions, process syscall
argument handling, user-argument boundaries and dispatch slots, UART
register order and polling limits, keyboard modifiers, display positioning,
integer formatting, console editing and EOF behavior, byte fill and copy
boundaries, string comparison and termination, and argument-vector and
ELF segment checks, CPU selection, segment and address-space setup,
first-process initialization, interrupt-gate and trap decisions, interrupt
controller register order, IDE polling, commands, and completion, and
filesystem and allocator initialization and metadata, spinlock operation order,
inode unlock and lookup modes, console setup, MP firmware discovery, stack
frame traversal, bootstrap and application processor startup order, APIC
register access, RTC snapshot and conversion behavior, IDTR encoding,
interrupt input dispatch, CPU indexes, console format parsing, panic and
process diagnostics, and the remaining process syscall wrappers.
Compiler errors and QEMU failures go back to the model for repair.

By default, each invocation translates the next pending step. To finish all
configured stages or run checks without a model request, use:

```bash
./example_projects/xv6_OS/translate-xv6.sh --through sys_exit
./example_projects/xv6_OS/translate-xv6.sh --check-only
./example_projects/xv6_OS/translate-xv6.sh --baseline
```

Add `--usertests` to require `ALL TESTS PASSED` from the full upstream
suite. Use `--check-only --usertests` to run it on the latest checkpoint.
Running `--through sys_exit --usertests` verifies and saves each pending
stage in order.
The archived C kernel can hang in the concurrent `linkunlink` test,
so the default gate uses the focused checks above.

Each run ends with its status and a count of verified translation files
out of the configured stages. A failed run still reports the verified
count and the next pending stage. A translation or draft failure also
prints the target Rust filename, such as `Failed file: sys_chdir.rs.`
Drafts do not count until a checkpoint passes verification and is saved.

Checkpoints live in `example_projects/xv6_OS/generated/`. Git tracks each
accepted step's Rust function, translation plan, and build and verification
logs. The runner saves the two bootable disk images locally. It reuses the
accepted Rust functions on the next step and applies its integration patches
in a temporary copy of the upstream source. Use `--output-dir` for a separate run.

The 188 stages cover routines in the C source files linked into the default
disk-backed kernel. The result is a mixed C and Rust kernel. It keeps C
adapters, inline hardware operations, and the existing assembly. The bootloader,
user programs, host tools, and alternate memory-backed IDE driver are outside
this stage count.
