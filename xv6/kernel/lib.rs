#![no_std]
// Prevent LLVM from replacing the copy loops with calls back into memmove.
#![no_builtins]

pub mod fs;
pub mod string;

#[cfg(not(test))]
unsafe extern "C" {
    fn panic(message: *const u8) -> !;
}

// The hosted Rust test harness already provides a panic handler via std.
#[cfg(not(test))]
#[panic_handler]
fn rust_panic(_: &core::panic::PanicInfo<'_>) -> ! {
    // SAFETY: The message has static storage and is NUL-terminated.
    unsafe { panic(c"Rust kernel panic".as_ptr().cast()) }
}
