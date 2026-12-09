pub fn acquiresleep(
    locked: bool,
    current_pid: impl FnOnce() -> i32,
) -> Option<i32> {
    if locked {
        return None;
    }

    Some(current_pid())
}
