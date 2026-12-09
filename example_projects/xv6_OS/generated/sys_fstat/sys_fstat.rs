pub fn sys_fstat(
    stat_size: i32,
    lookup: impl FnOnce() -> bool,
    check_buffer: impl FnOnce(i32) -> bool,
) -> bool {
    if !lookup() {
        return false;
    }
    check_buffer(stat_size)
}
