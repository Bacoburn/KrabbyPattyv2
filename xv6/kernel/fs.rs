//! C ABI adapter for the Rust portion of xv6's fs.c.

#[path = "../translation/fs.rs"]
mod translation;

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
