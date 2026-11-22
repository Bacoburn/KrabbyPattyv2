//! C ABI adapter for the Rust portion of xv6's fs.c.

#[path = "../translation/fs.rs"]
mod translation;

#[cfg(xv6_trial_namecmp)]
#[path = "../translation/trial_namecmp.rs"]
mod trial_namecmp;

#[cfg(not(xv6_trial_namecmp))]
use translation::namecmp as compare_name;
#[cfg(xv6_trial_namecmp)]
use trial_namecmp::namecmp as compare_name;

const DIRSIZ: usize = 14;

/// Copy a path component and return the remaining C path, or NULL.
///
/// # Safety
/// `path` must point to a readable NUL-terminated string, and `name` must
/// point to a separate writable buffer of at least DIRSIZ bytes. The name
/// buffer may contain uninitialized bytes.
#[cfg_attr(all(target_arch = "x86", not(test)), no_mangle)]
pub unsafe extern "C" fn xv6_rust_skipelem(path: *mut u8, name: *mut u8) -> *mut u8 {
    // SAFETY: The caller supplies a valid C string within xv6's address space.
    let len = unsafe { crate::string::strlen(path) } as usize;
    // SAFETY: The same readable range includes its trailing NUL.
    let bytes = unsafe { core::slice::from_raw_parts(path, len + 1) };
    // The C caller does not have to initialize name. Never borrow it as Rust
    // bytes or read its contents. Copy back only the bytes that xv6 writes.
    let mut component = [0; DIRSIZ];
    let Some(offset) = translation::skipelem(bytes, &mut component) else {
        return core::ptr::null_mut();
    };
    assert!(offset <= len);
    for (index, byte) in component.into_iter().enumerate() {
        // SAFETY: Each index lies within the caller's writable name buffer.
        unsafe { name.add(index).write(byte) };
        if byte == 0 {
            break;
        }
    }
    path.wrapping_add(offset)
}

// The C callers pass either a fixed-width name or a short C string.
unsafe fn read_name(input: *const u8) -> [u8; DIRSIZ] {
    let mut name = [0; DIRSIZ];
    for (index, byte) in name.iter_mut().enumerate() {
        // SAFETY: The input is readable through its NUL or DIRSIZ bytes.
        *byte = unsafe { input.add(index).read() };
        if *byte == 0 {
            break;
        }
    }
    name
}

/// # Safety
/// Each input must be readable through its first NUL or for DIRSIZ bytes,
/// whichever comes first. Bytes after a NUL may be uninitialized.
#[cfg_attr(all(target_arch = "x86", not(test)), no_mangle)]
pub unsafe extern "C" fn namecmp(left: *const u8, right: *const u8) -> i32 {
    // SAFETY: Both inputs satisfy the bounded read contract.
    let (left, right) = unsafe { (read_name(left), read_name(right)) };
    compare_name(&left, &right)
}

#[cfg(xv6_rust_dirlookup)]
unsafe extern "C" {
    fn readi(inode: *mut core::ffi::c_void, out: *mut u8, offset: u32, size: u32) -> i32;
}

/// Scan a locked directory and report a match (1), miss (0), or read error (-1).
///
/// # Safety
/// The inode must be a live, locked xv6 directory of `size` bytes. The name
/// must be readable through the first NUL or 14 bytes, whichever comes first.
/// Both output pointers must be writable and disjoint from the input objects.
#[cfg(xv6_rust_dirlookup)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_dirlookup_scan(
    inode: *mut core::ffi::c_void,
    size: u32,
    name: *const u8,
    result_offset: *mut u32,
    result_inode: *mut u16,
) -> i32 {
    // SAFETY: The caller provides a valid fixed-width name or C string.
    let name = unsafe { read_name(name) };
    match translation::dirlookup(size, &name, |offset| {
        let mut bytes = [0u8; 16];
        // SAFETY: The caller holds the live directory inode locked and the
        // local buffer has room for one on-disk directory entry.
        let count = unsafe { readi(inode, bytes.as_mut_ptr(), offset, 16) };
        if count != 16 {
            return None;
        }
        let [low, high, name @ ..] = bytes;
        Some((u16::from_le_bytes([low, high]), name))
    }) {
        Ok(Some((offset, inum))) => {
            assert!(offset < size && offset % 16 == 0 && inum != 0);
            // SAFETY: The caller supplies separate writable output locations.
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

#[cfg(xv6_rust_dirlookup)]
#[no_mangle]
pub extern "C" fn xv6_rust_dirlookup_test() -> i32 {
    let name = *b"abcdefghijklmn";
    let found = translation::dirlookup(48, &name, |offset| match offset {
        0 => Some((0, name)),
        16 => Some((257, name)),
        _ => None,
    });
    let missing = translation::dirlookup(16, &name, |_| Some((1, [b'x'; 14])));
    let short_read = translation::dirlookup(16, &name, |_| None);
    i32::from(found == Ok(Some((16, 257))) && missing == Ok(None) && short_read == Err(()))
}
