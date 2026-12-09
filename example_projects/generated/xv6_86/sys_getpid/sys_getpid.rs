pub fn sys_getpid(read_pid: impl FnOnce() -> i32) -> i32 {
    read_pid()
}
