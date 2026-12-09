pub fn wakeup1(
    slots: usize,
    mut sleeping_here: impl FnMut(usize) -> bool,
    mut wake: impl FnMut(usize),
) {
    if slots == 0 {
        return;
    }

    for i in 0..slots {
        if sleeping_here(i) {
            wake(i);
        }
    }
}
