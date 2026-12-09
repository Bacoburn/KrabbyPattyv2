pub fn sys_exit(exit: impl FnOnce()) -> i32 {
    exit();
    0
}
