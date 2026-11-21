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
    unsafe { panic(c"Rust memmove panic".as_ptr().cast()) }
}

/// # Safety
/// The caller must provide a readable source and a writable destination for
/// `len` bytes each when `len` is nonzero. Overlap and uninitialized bytes
/// (such as C struct padding) are allowed.
#[no_mangle]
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
