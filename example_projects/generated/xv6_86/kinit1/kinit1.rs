pub fn kinit1(
    init_lock: impl FnOnce(),
    set_locking: impl FnOnce(bool),
    add_pages: impl FnOnce(),
) {
    init_lock();
    set_locking(false);
    add_pages();
}
