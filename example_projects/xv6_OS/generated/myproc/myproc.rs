struct RestoreGuard<F: FnOnce()> {
    restore: Option<F>,
}

impl<F: FnOnce()> Drop for RestoreGuard<F> {
    fn drop(&mut self) {
        if let Some(f) = self.restore.take() {
            f();
        }
    }
}

pub fn myproc<T>(
    disable: impl FnOnce(),
    current: impl FnOnce() -> T,
    restore: impl FnOnce(),
) -> T {
    // Disable interrupts first
    disable();
    
    // Wrap restore in a guard to ensure it runs even if current() panics
    let guard = RestoreGuard {
        restore: Some(restore),
    };
    
    // Get the current process - this must run with interrupts disabled
    let result = current();
    
    // Drop the guard to run restore() before returning
    drop(guard);
    
    result
}
