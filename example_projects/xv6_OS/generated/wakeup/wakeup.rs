pub fn wakeup(
    lock: impl FnOnce(),
    wake: impl FnOnce(),
    unlock: impl FnOnce(),
) {
    lock();
    wake();
    unlock();
}
