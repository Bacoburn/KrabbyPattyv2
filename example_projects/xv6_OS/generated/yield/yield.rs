pub fn yield_cpu(
    lock: impl FnOnce(),
    runnable: impl FnOnce(),
    schedule: impl FnOnce(),
    unlock: impl FnOnce(),
) {
    // Acquire lock first
    lock();
    
    // Mark current process as runnable
    runnable();
    
    // Schedule - this will switch away and return later when this process is resumed
    schedule();
    
    // Release lock after schedule returns (when this process is resumed)
    unlock();
}
