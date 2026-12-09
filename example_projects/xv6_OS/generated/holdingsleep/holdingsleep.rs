pub fn holdingsleep(
    locked: bool,
    owner: i32,
    current_pid: impl FnOnce() -> i32,
) -> bool {
    if !locked {
        return false;
    }
    current_pid() == owner
}
