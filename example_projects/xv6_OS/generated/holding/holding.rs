pub fn holding(locked: bool, current_owner: impl FnOnce() -> bool) -> bool {
    if !locked {
        return false;
    }
    current_owner()
}
