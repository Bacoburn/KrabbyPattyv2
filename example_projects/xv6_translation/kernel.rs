#![no_std]

use core::ffi::c_char;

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
