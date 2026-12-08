pub fn scheduler(
    start: usize,
    slots: usize,
    mut state: impl FnMut(usize) -> i32,
) -> Option<usize> {
    if start >= slots {
        return None;
    }

    for i in start..slots {
        if state(i) == 3 {
            return Some(i);
        }
    }

    None
}
