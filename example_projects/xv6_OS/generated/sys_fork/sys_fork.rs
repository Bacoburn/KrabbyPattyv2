pub fn sys_fork(fork: impl FnOnce() -> i32) -> i32 {
    fork()
}
