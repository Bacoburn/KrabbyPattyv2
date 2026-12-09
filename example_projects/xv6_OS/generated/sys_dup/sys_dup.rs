pub fn sys_dup(
    allocate: impl FnOnce() -> i32,
    retain: impl FnOnce(),
) -> i32 {
    let fd = allocate();
    if fd < 0 {
        return -1;
    }
    retain();
    fd
}
