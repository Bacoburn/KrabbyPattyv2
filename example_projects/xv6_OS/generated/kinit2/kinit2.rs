use core::panic::PanicInfo;

/// Initializes the kernel memory allocator by first adding kernel pages to the free pool,
/// then enabling the allocator lock.
///
/// # Safety
/// This function is safe because:
/// - `add_pages` and `set_locking` are guaranteed to be called exactly once each.
/// - `add_pages` is always invoked before `set_locking(true)`.
/// - No `unsafe` code is used; correctness relies on the caller-provided closures.
pub fn kinit2(add_pages: impl FnOnce(), set_locking: impl FnOnce(bool)) {
    // Ensure `add_pages` runs first; if it panics, `set_locking(true)` is never invoked.
    add_pages();
    
    // Only proceed if `add_pages` succeeded; enable locking after pages are added.
    set_locking(true);
}
