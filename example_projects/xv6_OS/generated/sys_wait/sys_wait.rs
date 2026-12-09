pub fn sys_wait(wait: impl FnOnce() -> i32) -> i32 {
    wait()
}
