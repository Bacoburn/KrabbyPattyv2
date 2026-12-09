pub fn sys_uptime(
    lock: impl FnOnce(),
    ticks: impl FnOnce() -> u32,
    unlock: impl FnOnce(),
) -> i32 {
    lock();
    let t = ticks();
    unlock();
    t as i32
}
