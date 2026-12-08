pub fn sys_close(
    lookup: impl FnOnce() -> Option<i32>,
    detach: impl FnOnce(i32),
) -> i32 {
    match lookup() {
        Some(fd) => {
            detach(fd);
            0
        }
        None => -1,
    }
}
