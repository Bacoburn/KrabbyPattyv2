use core::sync::atomic::{AtomicU32, Ordering};

#[repr(C)]
pub struct SpinLock {
    locked: AtomicU32,
}

impl SpinLock {
    pub const fn new() -> Self {
        SpinLock {
            locked: AtomicU32::new(0),
        }
    }
}

#[repr(C)]
pub struct Pipe {
    pub readopen: i32,
    pub writeopen: i32,
    pub nwrite: i32,
    pub nread: i32,
    pub lock: SpinLock,
}

pub fn pipealloc(
    allocate_read: impl FnOnce() -> bool,
    allocate_write: impl FnOnce() -> bool,
    allocate_buffer: impl FnOnce() -> bool,
) -> bool {
    // Attempt allocations in strict order: read, write, buffer.
    // Stop at the first failure and return false.
    // Only if all three succeed do we return true (no further work needed
    // because the closures are assumed to handle resource allocation and
    // the actual pipe/file setup is performed by the C adapter after this call).
    if !allocate_read() {
        return false;
    }
    if !allocate_write() {
        return false;
    }
    if !allocate_buffer() {
        return false;
    }
    
    true
}
