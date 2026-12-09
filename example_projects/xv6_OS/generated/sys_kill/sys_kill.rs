pub fn sys_kill(
    pid: impl FnOnce() -> Option<i32>,
    kill: impl FnOnce(i32) -> i32,
) -> i32 {
    match pid() {
        None => -1,
        Some(p) => kill(p),
    }
}
