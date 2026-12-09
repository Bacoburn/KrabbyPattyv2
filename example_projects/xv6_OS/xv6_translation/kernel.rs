#![no_std]

use core::ffi::c_char;
#[cfg(xv6_rust_fileread)]
use core::ffi::c_void;

#[cfg(xv6_rust_readi)]
mod kernel_inode_io;

#[cfg(xv6_rust_itrunc)]
mod kernel_block_alloc;

#[cfg(xv6_rust_ialloc)]
mod kernel_inode_metadata;

#[cfg(xv6_rust_bget)]
mod kernel_buffer_cache;

#[cfg(xv6_rust_read_head)]
mod kernel_log;

#[cfg(xv6_rust_filealloc)]
mod kernel_file;

#[cfg(xv6_rust_kalloc)]
mod kernel_pages;

#[cfg(xv6_rust_holding)]
mod kernel_locks;

#[cfg(xv6_rust_walkpgdir)]
mod kernel_vm;

#[cfg(xv6_rust_allocproc)]
mod kernel_proc;

#[cfg(xv6_rust_wakeup)]
mod kernel_syscall;

#[cfg(xv6_rust_uartgetc)]
mod kernel_console;

#[cfg(xv6_rust_memset)]
mod kernel_strings;

#[cfg(xv6_rust_mycpu)]
mod kernel_boot;

#[cfg(xv6_rust_lapicid)]
mod kernel_hardware;

#[cfg(xv6_rust_ideintr)]
mod kernel_storage;

#[cfg(xv6_rust_initlock)]
mod kernel_setup;

#[cfg(xv6_rust_mpsearch)]
mod kernel_start;

#[cfg(xv6_rust_lapicw)]
mod kernel_interrupts;

#[cfg(xv6_rust_microdelay)]
mod kernel_diagnostics;

#[path = "namecmp.rs"]
#[forbid(unsafe_code)]
mod generated_namecmp;

#[cfg(xv6_rust_skipelem)]
#[path = "skipelem.rs"]
#[forbid(unsafe_code)]
mod generated_skipelem;

#[cfg(xv6_rust_dirlookup)]
#[forbid(unsafe_code)]
mod generated_dirlookup {
    use super::generated_namecmp::namecmp;
    include!("dirlookup.rs");
}

#[cfg(xv6_rust_namex)]
#[path = "namex.rs"]
#[forbid(unsafe_code)]
mod generated_namex;

#[cfg(xv6_rust_dirlink)]
#[path = "dirlink.rs"]
#[forbid(unsafe_code)]
mod generated_dirlink;

#[cfg(xv6_rust_isdirempty)]
#[path = "isdirempty.rs"]
#[forbid(unsafe_code)]
mod generated_isdirempty;

#[cfg(xv6_rust_sys_unlink)]
#[derive(PartialEq, Eq)]
pub enum UnlinkError {
    Rejected,
    BadLinkCount,
}

#[cfg(xv6_rust_sys_unlink)]
#[forbid(unsafe_code)]
mod generated_sys_unlink {
    use super::UnlinkError;
    include!("sys_unlink.rs");
}

#[cfg(xv6_rust_sys_link)]
#[path = "sys_link.rs"]
#[forbid(unsafe_code)]
mod generated_sys_link;

#[cfg(xv6_rust_create)]
#[path = "create.rs"]
#[forbid(unsafe_code)]
mod generated_create;

#[cfg(xv6_rust_sys_open)]
#[path = "sys_open.rs"]
#[forbid(unsafe_code)]
mod generated_sys_open;

#[cfg(xv6_rust_fileread)]
#[path = "fileread.rs"]
#[forbid(unsafe_code)]
mod generated_fileread;

#[cfg(xv6_rust_filewrite)]
#[derive(PartialEq, Eq)]
pub enum WriteError {
    InvalidFile,
    ShortWrite,
}

#[cfg(xv6_rust_filewrite)]
#[forbid(unsafe_code)]
mod generated_filewrite {
    use super::WriteError;
    include!("filewrite.rs");
}

extern "C" {
    fn panic(message: *const c_char) -> !;

    #[cfg(xv6_rust_skipelem)]
    fn strlen(path: *const u8) -> i32;

    #[cfg(xv6_rust_dirlookup)]
    fn readi(inode: *mut core::ffi::c_void, out: *mut u8, offset: u32, size: u32) -> i32;

    #[cfg(xv6_rust_namex)]
    fn xv6_namex_visit(
        current: *mut *mut core::ffi::c_void,
        name: *mut u8,
        stop_at_parent: i32,
    ) -> i32;

    #[cfg(xv6_rust_sys_unlink)]
    fn xv6_unlink_lookup(work: *mut core::ffi::c_void, links: *mut i16, is_dir: *mut i32) -> i32;

    #[cfg(xv6_rust_sys_unlink)]
    fn xv6_unlink_empty(work: *mut core::ffi::c_void) -> i32;

    #[cfg(xv6_rust_sys_link)]
    fn xv6_link_reserve(source: *mut core::ffi::c_void);

    #[cfg(xv6_rust_sys_link)]
    fn xv6_link_insert(source: *mut core::ffi::c_void, new_path: *mut u8) -> i32;

    #[cfg(xv6_rust_sys_link)]
    fn xv6_link_rollback(source: *mut core::ffi::c_void);

    #[cfg(xv6_rust_create)]
    fn xv6_create_allocate(work: *mut core::ffi::c_void);

    #[cfg(xv6_rust_create)]
    fn xv6_create_directory(work: *mut core::ffi::c_void);

    #[cfg(xv6_rust_create)]
    fn xv6_create_install(work: *mut core::ffi::c_void);

    #[cfg(xv6_rust_sys_open)]
    fn xv6_open_inode(work: *mut core::ffi::c_void, create_file: i32) -> i32;

    #[cfg(xv6_rust_sys_open)]
    fn xv6_open_descriptor(work: *mut core::ffi::c_void) -> i32;

    #[cfg(xv6_rust_fileread)]
    fn xv6_fileread_pipe(file: *mut c_void, addr: *mut u8, count: i32) -> i32;

    #[cfg(xv6_rust_fileread)]
    fn xv6_fileread_inode(file: *mut c_void, addr: *mut u8, count: i32) -> i32;

    #[cfg(xv6_rust_filewrite)]
    fn xv6_filewrite_pipe(file: *mut c_void, addr: *mut u8, count: i32) -> i32;

    #[cfg(xv6_rust_filewrite)]
    fn xv6_filewrite_chunk(file: *mut c_void, addr: *mut u8, start: i32, count: i32) -> i32;
}

#[panic_handler]
fn rust_panic(_: &core::panic::PanicInfo<'_>) -> ! {
    // SAFETY: The message is a static NUL-terminated string.
    unsafe { panic(c"Rust kernel panic".as_ptr()) }
}

const DIRSIZ: usize = 14;
#[cfg(xv6_rust_dirlookup)]
const DIRENT_SIZE: usize = 2 + DIRSIZ;

// xv6 passes both fixed-width names and short C strings. Read only up to the
// first NUL or DIRSIZ bytes because the rest of the buffer may be uninitialized.
unsafe fn read_name(input: *const u8) -> [u8; DIRSIZ] {
    let mut name = [0; DIRSIZ];
    for (index, byte) in name.iter_mut().enumerate() {
        // SAFETY: The caller supplies a readable name through this index.
        *byte = unsafe { input.add(index).read() };
        if *byte == 0 {
            break;
        }
    }
    name
}

/// # Safety
/// Each pointer is readable through its first NUL or DIRSIZ bytes.
#[no_mangle]
pub unsafe extern "C" fn namecmp(left: *const u8, right: *const u8) -> i32 {
    // SAFETY: Both names meet the bounded read contract.
    let (left, right) = unsafe { (read_name(left), read_name(right)) };
    generated_namecmp::namecmp(&left, &right)
}

// The caller supplies a NUL-terminated path slice and a separate writable
// DIRSIZ buffer. Copy only the bytes skipelem writes to the C buffer.
#[cfg(xv6_rust_skipelem)]
unsafe fn copy_component(path: &[u8], name: *mut u8) -> Option<(usize, [u8; DIRSIZ])> {
    let mut component = [0; DIRSIZ];
    let offset = generated_skipelem::skipelem(path, &mut component)?;
    assert!(offset < path.len());
    for (index, &byte) in component.iter().enumerate() {
        // SAFETY: Each index is within the writable destination.
        unsafe { name.add(index).write(byte) };
        if byte == 0 {
            break;
        }
    }
    Some((offset, component))
}

/// # Safety
/// The path is a readable C string and name is a separate writable DIRSIZ buffer.
#[cfg(xv6_rust_skipelem)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_skipelem(path: *mut u8, name: *mut u8) -> *mut u8 {
    // SAFETY: Both buffers meet their contracts.
    let len = unsafe { strlen(path) } as usize;
    let bytes = unsafe { core::slice::from_raw_parts(path, len + 1) };
    match unsafe { copy_component(bytes, name) } {
        Some((offset, _)) => path.wrapping_add(offset),
        None => core::ptr::null_mut(),
    }
}

/// # Safety
/// The path and name meet the skipelem buffer contracts. The caller holds
/// a filesystem transaction and provides a separate writable inode slot
/// owning an unlocked inode reference.
#[cfg(xv6_rust_namex)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_namex(
    path: *const u8,
    want_parent: i32,
    name: *mut u8,
    current: *mut *mut core::ffi::c_void,
) -> i32 {
    // SAFETY: The path is readable through the first NUL.
    let len = unsafe { strlen(path) } as usize;
    let path = unsafe { core::slice::from_raw_parts(path, len + 1) };
    let found = generated_namex::namex(
        path,
        want_parent != 0,
        |remaining| {
            // Safe Rust can supply a subslice without the terminating NUL.
            assert!(remaining.last() == Some(&0));
            // SAFETY: name is writable for DIRSIZ bytes and disjoint from path.
            unsafe { copy_component(remaining, name) }
        },
        |mut component, stop_at_parent| {
            // SAFETY: current belongs to the C caller for this transaction,
            // and component is a fully initialized DIRSIZ buffer.
            unsafe {
                xv6_namex_visit(current, component.as_mut_ptr(), i32::from(stop_at_parent)) != 0
            }
        },
    );
    i32::from(found)
}

// The caller keeps the directory locked for the duration of the read.
#[cfg(xv6_rust_dirlookup)]
unsafe fn read_dirent(inode: *mut core::ffi::c_void, offset: u32) -> Option<(u16, [u8; DIRSIZ])> {
    let mut bytes = [0u8; DIRENT_SIZE];
    // SAFETY: The inode is locked and bytes is a full-sized writable record.
    let count = unsafe { readi(inode, bytes.as_mut_ptr(), offset, DIRENT_SIZE as u32) };
    if count != DIRENT_SIZE as i32 {
        return None;
    }
    let [low, high, name @ ..] = bytes;
    Some((u16::from_le_bytes([low, high]), name))
}

/// Return 1 on a match, 0 on a miss, or -1 on a read error.
///
/// # Safety
/// The inode stays locked and live, the name is readable through its first
/// NUL or DIRSIZ bytes, and both outputs point to separate writable locations.
#[cfg(xv6_rust_dirlookup)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_dirlookup_scan(
    inode: *mut core::ffi::c_void,
    size: u32,
    name: *const u8,
    result_offset: *mut u32,
    result_inode: *mut u16,
) -> i32 {
    // SAFETY: The caller supplies a valid name as in namecmp.
    let name = unsafe { read_name(name) };
    match generated_dirlookup::dirlookup(size, &name, |offset| unsafe {
        read_dirent(inode, offset)
    }) {
        Ok(Some((offset, inum))) => {
            assert!(offset < size && offset % 16 == 0 && inum != 0);
            // SAFETY: Both output pointers meet the caller's write contract.
            unsafe {
                result_offset.write(offset);
                result_inode.write(inum);
            }
            1
        }
        Ok(None) => 0,
        Err(()) => -1,
    }
}

/// Return 1 for an insertion, 0 for a duplicate, or -1 on a read error.
/// # Safety
/// The directory remains live and locked. The name is readable through its
/// first NUL or DIRSIZ bytes and both outputs are separate writable locations.
#[cfg(xv6_rust_dirlink)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_dirlink_entry(
    inode: *mut core::ffi::c_void,
    size: u32,
    name: *const u8,
    inum: u32,
    already_exists: i32,
    result_offset: *mut u32,
    result_entry: *mut [u8; DIRENT_SIZE],
) -> i32 {
    // SAFETY: The caller supplies a valid bounded name.
    let name = unsafe { read_name(name) };
    let entry = generated_dirlink::dirlink(size, &name, inum, already_exists != 0, |offset| {
        // SAFETY: The C caller keeps the directory locked throughout the scan.
        unsafe { read_dirent(inode, offset) }.map(|(inum, _)| inum)
    });
    match entry {
        Ok(Some((offset, bytes))) => {
            assert!(already_exists == 0 && offset <= size && offset % DIRENT_SIZE as u32 == 0);
            // SAFETY: Both output pointers meet the caller's write contract.
            unsafe {
                result_offset.write(offset);
                result_entry.write(bytes);
            }
            1
        }
        Ok(None) => 0,
        Err(()) => -1,
    }
}

/// Return 1 for an empty directory, 0 for a live entry, or -1 on a read error.
/// # Safety
/// The inode must be a live directory and remain locked throughout the scan.
#[cfg(xv6_rust_isdirempty)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_isdirempty(inode: *mut core::ffi::c_void, size: u32) -> i32 {
    match generated_isdirempty::isdirempty(size, |offset| {
        // SAFETY: The C caller keeps the directory locked throughout the scan.
        unsafe { read_dirent(inode, offset) }.map(|(inum, _)| inum)
    }) {
        Ok(empty) => i32::from(empty),
        Err(()) => -1,
    }
}

/// # Safety
/// `work` points to the C caller's active unlink transaction with a locked
/// parent. `name` is readable through its first NUL or DIRSIZ bytes.
#[cfg(xv6_rust_sys_unlink)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_unlink(work: *mut core::ffi::c_void, name: *const u8) -> i32 {
    // SAFETY: The C caller supplies a readable bounded name.
    let name = unsafe { read_name(name) };
    let result = generated_sys_unlink::sys_unlink(
        &name,
        || {
            // A reserved name could make lookup lock the parent a second time.
            assert!(!(name[0] == b'.' && (name[1] == 0 || (name[1] == b'.' && name[2] == 0))));
            let mut links = 0;
            let mut is_dir = 0;
            // SAFETY: The C adapter holds the parent lock and owns the inode slots.
            let found = unsafe { xv6_unlink_lookup(work, &mut links, &mut is_dir) };
            (found != 0).then_some((is_dir != 0, links, is_dir != 0))
        },
        |&is_dir| {
            // The opaque token comes from a successful lookup. C keeps that
            // target locked until the generated function returns.
            assert!(is_dir);
            unsafe { xv6_unlink_empty(work) != 0 }
        },
    );
    match result {
        Ok(_) => 0,
        Err(UnlinkError::Rejected) => -1,
        Err(UnlinkError::BadLinkCount) => -2,
    }
}

/// # Safety
/// The caller owns a locked source inode and an active transaction, supplies
/// a valid new path, and provides a writable initialized source lock flag.
#[cfg(xv6_rust_sys_link)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_link(
    source: *mut core::ffi::c_void,
    new_path: *mut u8,
    is_directory: i32,
    source_locked: *mut i32,
) -> i32 {
    let linked = generated_sys_link::sys_link(
        is_directory != 0,
        || {
            assert!(is_directory == 0);
            // SAFETY: The C caller holds the source lock. The reservation
            // releases it, and the caller still owns the inode reference.
            unsafe {
                xv6_link_reserve(source);
                source_locked.write(0);
            }
        },
        |&()| {
            // SAFETY: The token is available only after releasing the source lock.
            unsafe { xv6_link_insert(source, new_path) != 0 }
        },
        |()| {
            // SAFETY: Reservation released the lock and incremented the count.
            unsafe { xv6_link_rollback(source) }
        },
    );
    if linked {
        0
    } else {
        -1
    }
}

/// # Safety
/// The C context belongs to an active transaction and contains either a
/// locked existing inode or the locked parent of a missing path component.
#[cfg(xv6_rust_create)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_create(
    work: *mut core::ffi::c_void,
    kind: i16,
    existing_kind: i16,
) -> i32 {
    let existing = (existing_kind != 0).then_some((false, existing_kind));
    let selected = generated_create::create(
        kind,
        existing,
        || {
            assert!(existing_kind == 0);
            // SAFETY: C holds the parent lock and has found no existing entry.
            unsafe { xv6_create_allocate(work) }
            true
        },
        |&new_inode| {
            assert!(new_inode && kind == 1);
            // SAFETY: The allocation token guarantees C holds both locks.
            unsafe { xv6_create_directory(work) }
        },
        |&new_inode| {
            assert!(new_inode);
            // SAFETY: C holds the parent and new inode locks.
            unsafe { xv6_create_install(work) }
        },
    );
    i32::from(selected.is_some())
}

/// Return the readable/writable bits on success, or -1 on failure.
/// # Safety
/// The C context is initialized for a validated path and an active transaction.
#[cfg(xv6_rust_sys_open)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_open(work: *mut core::ffi::c_void, mode: i32) -> i32 {
    let result = generated_sys_open::sys_open(
        mode,
        |create_file| {
            // SAFETY: The C context owns any inode acquired by this call.
            let kind = unsafe { xv6_open_inode(work, i32::from(create_file)) };
            (kind >= 0).then_some(((), kind != 0))
        },
        |()| {
            // SAFETY: The token confirms the context owns a locked inode.
            let fd = unsafe { xv6_open_descriptor(work) };
            (fd >= 0).then_some(())
        },
    );
    match result {
        Some(((), readable, writable)) => i32::from(readable) | (i32::from(writable) << 1),
        None => -1,
    }
}

#[cfg(xv6_rust_fileread)]
#[no_mangle]
pub extern "C" fn xv6_rust_advance_file_offset(offset: u32, result: i32) -> u32 {
    generated_fileread::advance_file_offset(offset, result)
}

/// # Safety
/// The C caller owns a live file reference and a buffer valid for the read.
#[cfg(xv6_rust_fileread)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_fileread(
    file: *mut c_void,
    addr: *mut u8,
    count: i32,
    readable: i32,
    kind: i32,
) -> i32 {
    let result = generated_fileread::fileread(
        readable != 0,
        kind,
        || {
            assert!(readable != 0 && kind == 1);
            // SAFETY: The file is a readable pipe and the buffer is valid.
            unsafe { xv6_fileread_pipe(file, addr, count) }
        },
        || {
            assert!(readable != 0 && kind == 2);
            // SAFETY: The file is a readable inode and the buffer is valid.
            unsafe { xv6_fileread_inode(file, addr, count) }
        },
    );
    match result {
        Ok(count) => count,
        Err(()) => unsafe { panic(c"fileread".as_ptr()) },
    }
}

/// # Safety
/// The C caller owns a live file reference and a buffer valid for the write.
#[cfg(xv6_rust_filewrite)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_filewrite(
    file: *mut c_void,
    addr: *mut u8,
    count: i32,
    writable: i32,
    kind: i32,
    max_chunk: i32,
) -> i32 {
    let result = generated_filewrite::filewrite(
        writable != 0,
        kind,
        count,
        max_chunk,
        || {
            require_filewrite(
                writable != 0 && kind == 1,
                c"filewrite: pipe callback on wrong file",
            );
            // SAFETY: The file is a writable pipe and the buffer is valid.
            unsafe { xv6_filewrite_pipe(file, addr, count) }
        },
        |start, len| {
            require_filewrite(
                writable != 0 && kind == 2,
                c"filewrite: inode callback on wrong file",
            );
            require_filewrite(
                start >= 0 && len > 0 && len <= max_chunk && len <= count && start <= count - len,
                c"filewrite: write_chunk(offset, length) is outside the buffer or log limit",
            );
            // SAFETY: The live file is a writable inode and the checked range
            // lies in the caller's buffer. C holds the lock during I/O.
            unsafe { xv6_filewrite_chunk(file, addr, start, len) }
        },
    );
    match result {
        Ok(count) => count,
        Err(WriteError::InvalidFile) => unsafe { panic(c"filewrite".as_ptr()) },
        Err(WriteError::ShortWrite) => unsafe { panic(c"short filewrite".as_ptr()) },
    }
}

#[cfg(xv6_rust_dirlookup)]
#[no_mangle]
pub extern "C" fn xv6_rust_dirlookup_test() -> i32 {
    use generated_dirlookup::dirlookup;

    let name = *b"abcdefghijklmn";
    let mut reads = 0;
    let found = dirlookup(48, &name, |offset| {
        reads += 1;
        match offset {
            0 => Some((0, name)),
            16 => Some((257, name)),
            _ => Some((9, name)),
        }
    });
    let missing = dirlookup(16, &name, |_| Some((1, [b'x'; DIRSIZ])));
    let short_read = dirlookup(16, &name, |_| None);
    let empty = dirlookup(0, &name, |_| panic!("read from an empty directory"));
    i32::from(
        found == Ok(Some((16, 257)))
            && reads == 2
            && missing == Ok(None)
            && short_read == Err(())
            && empty == Ok(None),
    )
}

#[cfg(xv6_rust_dirlink)]
#[no_mangle]
pub extern "C" fn xv6_rust_dirlink_test() -> i32 {
    use generated_dirlink::dirlink;

    let full_name = b"abcdefghijklmn";
    let short_name = b"x\0\0\0\0\0\0\0\0\0\0\0\0\0";
    let duplicate = dirlink(32, full_name, 7, true, |_| panic!("read on duplicate link"));
    let append = dirlink(16, full_name, 0xabcd_1234, false, |offset| {
        (offset == 0).then_some(7)
    });
    let empty = dirlink(0, short_name, 7, false, |_| {
        panic!("read from an empty directory")
    });
    let reused = dirlink(48, short_name, 7, false, |offset| match offset {
        0 => Some(2),
        16 => Some(0),
        _ => panic!("read past the first free slot"),
    });
    let short_read = dirlink(32, short_name, 7, false, |offset| {
        (offset == 0).then_some(2)
    });
    let short_entry = *b"\x07\x00x\0\0\0\0\0\0\0\0\0\0\0\0\0";
    i32::from(
        duplicate == Ok(None)
            && append == Ok(Some((16, *b"\x34\x12abcdefghijklmn")))
            && empty == Ok(Some((0, short_entry)))
            && reused == Ok(Some((16, short_entry)))
            && short_read == Err(()),
    )
}

#[cfg(xv6_rust_isdirempty)]
#[no_mangle]
pub extern "C" fn xv6_rust_isdirempty_test() -> i32 {
    use generated_isdirempty::isdirempty;

    let dot_entries_only = isdirempty(32, |_| panic!("read a dot entry"));
    let mut empty_reads = 0;
    let cleared = isdirempty(64, |offset| {
        assert!(offset == 32 + empty_reads * 16);
        empty_reads += 1;
        Some(0)
    });
    let occupied = isdirempty(80, |offset| match offset {
        32 => Some(0),
        48 => Some(7),
        _ => panic!("read outside the occupied-directory scan"),
    });
    let short_read = isdirempty(64, |offset| {
        assert!(offset == 32);
        None
    });
    i32::from(
        dot_entries_only == Ok(true)
            && cleared == Ok(true)
            && empty_reads == 2
            && occupied == Ok(false)
            && short_read == Err(()),
    )
}

#[cfg(xv6_rust_sys_unlink)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_unlink_test() -> i32 {
    use generated_sys_unlink::sys_unlink;

    let mut name = [0; DIRSIZ];
    name[0] = b'.';
    for next in [0, b'.'] {
        name[1] = next;
        if sys_unlink::<()>(
            &name,
            || panic!("looked up a reserved name"),
            |_| panic!("scanned a reserved name"),
        ) != Err(UnlinkError::Rejected)
        {
            return 0;
        }
    }
    name[1] = b'x';
    let no_scan = |_: &u8| -> bool { panic!("unexpected directory scan") };
    i32::from(
        sys_unlink(&name, || None, no_scan) == Err(UnlinkError::Rejected)
            && sys_unlink(&name, || Some((1, 0, true)), no_scan) == Err(UnlinkError::BadLinkCount)
            && sys_unlink(&name, || Some((2, 1, false)), no_scan) == Ok(2)
            && sys_unlink(&name, || Some((3, 1, true)), |_| false) == Err(UnlinkError::Rejected)
            && sys_unlink(&name, || Some((4, 1, true)), |target| *target == 4) == Ok(4),
    )
}

#[cfg(xv6_rust_sys_link)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_link_test() -> i32 {
    use core::cell::Cell;
    use generated_sys_link::sys_link;

    for (is_dir, insert_ok, expected_trace) in
        [(true, false, 0), (false, true, 12), (false, false, 123)]
    {
        let trace = Cell::new(0);
        let result = sys_link(
            is_dir,
            || {
                trace.set(1);
                7
            },
            |&token| {
                assert!(token == 7);
                trace.set(trace.get() * 10 + 2);
                insert_ok
            },
            |token| {
                assert!(token == 7);
                trace.set(trace.get() * 10 + 3);
            },
        );
        if result != insert_ok || trace.get() != expected_trace {
            return 0;
        }
    }
    1
}

#[cfg(xv6_rust_create)]
#[no_mangle]
pub extern "C" fn xv6_rust_create_test() -> i32 {
    use core::cell::Cell;
    use generated_create::create;

    let no_alloc = || -> u8 { panic!("allocated over an existing inode") };
    let no_update = |_: &u8| panic!("changed an existing inode");
    for (kind, stored, expected) in [
        (2, 2, Some(7)),
        (2, 1, None),
        (2, 3, None),
        (1, 2, None),
        (3, 3, None),
    ] {
        if create(kind, Some((7, stored)), no_alloc, no_update, no_update) != expected {
            return 0;
        }
    }
    for (kind, expected_trace) in [(1, 123), (2, 13), (3, 13)] {
        let trace = Cell::new(0);
        let new = create(
            kind,
            None,
            || {
                trace.set(1);
                7
            },
            |_| trace.set(trace.get() * 10 + 2),
            |_| trace.set(trace.get() * 10 + 3),
        );
        if new != Some(7) || trace.get() != expected_trace {
            return 0;
        }
    }
    1
}

#[cfg(xv6_rust_sys_open)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_open_test() -> i32 {
    use core::cell::Cell;
    use generated_sys_open::sys_open;

    let cases = [
        (0, true, false, Some((9, true, false))),
        (1, true, false, None),
        (0x40, true, false, None),
        (0x200, false, true, Some((9, true, false))),
        (0x201, false, true, Some((9, false, true))),
        (2, false, false, Some((9, true, true))),
        (3, false, false, Some((9, false, true))),
    ];
    for (mode, is_dir, creating, expected) in cases {
        let acquired = Cell::new(false);
        let allocated = Cell::new(false);
        let opened = sys_open(
            mode,
            |create_file| {
                assert!(create_file == creating);
                acquired.set(true);
                Some(((), is_dir))
            },
            |()| {
                allocated.set(true);
                Some(9)
            },
        );
        if opened != expected || !acquired.get() || allocated.get() != expected.is_some() {
            return 0;
        }
    }
    let missing = sys_open(
        0,
        |_| None::<((), bool)>,
        |()| -> Option<i32> { panic!("allocated without an inode") },
    );
    let no_fd = sys_open(0, |_| Some(((), false)), |()| None::<i32>);
    i32::from(missing.is_none() && no_fd.is_none())
}

#[cfg(xv6_rust_fileread)]
#[no_mangle]
pub extern "C" fn xv6_rust_fileread_test() -> i32 {
    use generated_fileread::{advance_file_offset, fileread};

    let no_read = || -> i32 { panic!("unexpected file read") };
    i32::from(
        fileread(false, 0, no_read, no_read) == Ok(-1)
            && fileread(true, 0, no_read, no_read) == Err(())
            && fileread(true, 1, || 3, no_read) == Ok(3)
            && fileread(true, 1, || -1, no_read) == Ok(-1)
            && fileread(true, 2, no_read, || 0) == Ok(0)
            && fileread(true, 2, no_read, || 7) == Ok(7)
            && advance_file_offset(9, 3) == 12
            && advance_file_offset(9, 0) == 9
            && advance_file_offset(9, -1) == 9
            && advance_file_offset(u32::MAX, 3) == 2,
    )
}

#[cfg(xv6_rust_filewrite)]
fn require_filewrite(ok: bool, message: &core::ffi::CStr) {
    if !ok {
        // SAFETY: The message is a readable NUL-terminated string.
        unsafe { panic(message.as_ptr()) }
    }
}

#[cfg(xv6_rust_filewrite)]
#[no_mangle]
pub extern "C" fn xv6_rust_filewrite_test() -> i32 {
    use generated_filewrite::filewrite;

    let no_pipe =
        || -> i32 { unsafe { panic(c"filewrite check: unexpected pipe callback".as_ptr()) } };
    let no_chunk =
        |_, _| -> i32 { unsafe { panic(c"filewrite check: unexpected inode callback".as_ptr()) } };
    let mut writes = 0;
    let full = filewrite(true, 2, 10, 4, no_pipe, |start, len| {
        let expected = [(0, 4), (4, 4), (8, 2)];
        require_filewrite(
            expected.get(writes) == Some(&(start, len)),
            c"filewrite check: expected write_chunk(offset, length) calls (0,4), (4,4), (8,2)",
        );
        writes += 1;
        len
    });
    require_filewrite(
        full == Ok(10) && writes == 3,
        c"filewrite check: full write must return 10 after three chunks",
    );

    let error = filewrite(true, 2, 10, 4, no_pipe, |start, len| {
        require_filewrite(
            len == 4 && (start == 0 || start == 4),
            c"filewrite check: stop immediately after a negative chunk result",
        );
        if start == 0 {
            len
        } else {
            -1
        }
    });
    require_filewrite(
        error == Ok(-1),
        c"filewrite check: negative chunk result returns Ok(-1) even after progress",
    );

    let short = filewrite(true, 2, 10, 4, no_pipe, |start, len| {
        require_filewrite(
            start == 0 && len == 4,
            c"filewrite check: stop after the first short chunk",
        );
        len - 1
    });
    require_filewrite(
        short == Err(WriteError::ShortWrite),
        c"filewrite check: nonnegative short chunk returns Err(WriteError::ShortWrite)",
    );

    require_filewrite(
        filewrite(false, 0, 5, 4, no_pipe, no_chunk) == Ok(-1)
            && filewrite(true, 0, 5, 4, no_pipe, no_chunk) == Err(WriteError::InvalidFile),
        c"filewrite check: reject nonwritable files before checking descriptor kind",
    );
    require_filewrite(
        filewrite(true, 1, 5, 4, || 3, no_chunk) == Ok(3)
            && filewrite(true, 1, 5, 4, || -1, no_chunk) == Ok(-1),
        c"filewrite check: return the signed pipe callback result unchanged",
    );
    require_filewrite(
        filewrite(true, 2, 0, 4, no_pipe, no_chunk) == Ok(0)
            && filewrite(true, 2, -1, 4, no_pipe, no_chunk) == Ok(-1),
        c"filewrite check: zero count returns Ok(0) and negative count returns Ok(-1)",
    );
    1
}
