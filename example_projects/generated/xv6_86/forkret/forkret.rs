pub fn forkret(
    unlock: impl FnOnce(),
    first: impl FnOnce() -> bool,
    init_inodes: impl FnOnce(),
    init_log: impl FnOnce(),
) {
    unlock();
    if first() {
        init_inodes();
        init_log();
    }
}
