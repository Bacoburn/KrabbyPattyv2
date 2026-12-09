pub fn trap(
    user: bool,
    timer: bool,
    mut state: impl FnMut() -> Option<(bool, bool)>,
    terminate: impl FnOnce(),
    give_up: impl FnOnce(),
) {
    let before = state();
    if user && before.is_some_and(|(killed, _)| killed) {
        terminate();
        return;
    }
    let scheduled = state();
    if timer && scheduled.is_some_and(|(_, running)| running) {
        give_up();
    }
    let after = state();
    if user && after.is_some_and(|(killed, _)| killed) {
        terminate();
    }
}
