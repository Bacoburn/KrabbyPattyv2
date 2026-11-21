#![no_std]
// Prevent LLVM from replacing the copy loops with calls back into memmove.
#![no_builtins]

#[allow(dead_code)]
#[path = "../translation/memmove.rs"]
mod translation;

use core::mem::MaybeUninit;

#[cfg(not(test))]
unsafe extern "C" {
    fn panic(message: *const u8) -> !;
}

// The hosted Rust test harness already provides a panic handler via std.
#[cfg(not(test))]
#[panic_handler]
fn rust_panic(_: &core::panic::PanicInfo<'_>) -> ! {
    // SAFETY: The message has static storage and is NUL-terminated.
    unsafe { panic(c"Rust string routine panic".as_ptr().cast()) }
}

/// # Safety
/// The caller must provide a readable source and a writable destination for
/// `len` bytes each when `len` is nonzero. Overlap and uninitialized bytes
/// (such as C struct padding) are allowed.
#[cfg_attr(all(target_arch = "x86", not(test)), export_name = "memmove")]
pub unsafe extern "C" fn xv6_rust_memmove(dst: *mut u8, src: *const u8, len: u32) -> *mut u8 {
    let input = src.cast::<MaybeUninit<u8>>();
    let output = dst.cast::<MaybeUninit<u8>>();
    if !core::ptr::eq(dst, src) {
        translation::for_each_copy_offset(dst.addr(), src.addr(), len as usize, |i| {
            // SAFETY: Both offsets are within the caller-provided ranges.
            // The iteration order preserves overlapping source bytes.
            unsafe { output.add(i).write(input.add(i).read()) }
        });
    }
    dst
}

/// # Safety
/// For nonzero `len`, `dst` must be writable for `len` bytes.
#[cfg_attr(all(target_arch = "x86", not(test)), no_mangle)]
pub unsafe extern "C" fn memset(dst: *mut u8, value: i32, len: u32) -> *mut u8 {
    for i in 0..len as usize {
        // SAFETY: Each offset is in the destination supplied by the caller.
        unsafe { dst.add(i).write(value as u8) }
    }
    dst
}

/// # Safety
/// For nonzero `len`, both pointers must be readable for `len` initialized bytes.
#[cfg_attr(all(target_arch = "x86", not(test)), no_mangle)]
pub unsafe extern "C" fn memcmp(left: *const u8, right: *const u8, len: u32) -> i32 {
    for i in 0..len as usize {
        // SAFETY: The caller provides both initialized ranges.
        let (left, right) = unsafe { (left.add(i).read(), right.add(i).read()) };
        if left != right {
            return i32::from(left) - i32::from(right);
        }
    }
    0
}

/// # Safety
/// Uses xv6's overlap-tolerant memcpy contract, identical to memmove.
#[cfg_attr(all(target_arch = "x86", not(test)), no_mangle)]
pub unsafe extern "C" fn memcpy(dst: *mut u8, src: *const u8, len: u32) -> *mut u8 {
    // SAFETY: The caller provides the same ranges required by memmove.
    unsafe { xv6_rust_memmove(dst, src, len) }
}

/// # Safety
/// Both strings must be readable through their NUL or `len` bytes, whichever
/// comes first.
#[cfg_attr(all(target_arch = "x86", not(test)), no_mangle)]
pub unsafe extern "C" fn strncmp(left: *const u8, right: *const u8, len: u32) -> i32 {
    for i in 0..len as usize {
        // SAFETY: Neither input ended on an earlier iteration.
        let (left, right) = unsafe { (left.add(i).read(), right.add(i).read()) };
        if left != right {
            return i32::from(left) - i32::from(right);
        }
        if left == 0 {
            break;
        }
    }
    0
}

/// # Safety
/// For positive `len`, the destination must be writable for `len` bytes and
/// the source readable through its NUL or `len` bytes. The ranges may overlap
/// if the bytes actually read are initialized at each step.
#[cfg_attr(all(target_arch = "x86", not(test)), no_mangle)]
pub unsafe extern "C" fn strncpy(dst: *mut u8, src: *const u8, len: i32) -> *mut u8 {
    let mut ended = false;
    for i in 0..len.max(0) as usize {
        // SAFETY: Once a NUL is read, only destination padding is accessed.
        let byte = if ended { 0 } else { unsafe { src.add(i).read() } };
        ended = byte == 0;
        // SAFETY: The destination has room for the full padded result.
        unsafe { dst.add(i).write(byte) };
    }
    dst
}

/// # Safety
/// For positive `len`, the destination must be writable for the copied
/// characters and the terminator. The source must be readable until its
/// NUL or `len - 1` bytes have been consumed.
#[cfg_attr(all(target_arch = "x86", not(test)), no_mangle)]
pub unsafe extern "C" fn safestrcpy(dst: *mut u8, src: *const u8, len: i32) -> *mut u8 {
    if len <= 0 {
        return dst;
    }
    for i in 0..(len - 1) as usize {
        // SAFETY: The caller guarantees these bytes up to the first NUL.
        let byte = unsafe { src.add(i).read() };
        unsafe { dst.add(i).write(byte) };
        if byte == 0 {
            return dst;
        }
    }
    // SAFETY: A truncated copy still has room for the terminator.
    unsafe { dst.add((len - 1) as usize).write(0) };
    dst
}

/// # Safety
/// The source must contain a readable NUL-terminated string with length
/// representable as an xv6 int.
#[cfg_attr(all(target_arch = "x86", not(test)), no_mangle)]
pub unsafe extern "C" fn strlen(src: *const u8) -> i32 {
    let mut len = 0;
    // SAFETY: The caller guarantees readable bytes through the NUL.
    while unsafe { src.add(len).read() } != 0 {
        len += 1;
    }
    len as i32
}
