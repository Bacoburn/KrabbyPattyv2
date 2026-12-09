pub fn fdalloc(
    slots: usize,
    mut occupied: impl FnMut(usize) -> bool,
) -> Option<usize> {
    if slots == 0 {
        return None;
    }

    for i in 0..slots {
        if !occupied(i) {
            return Some(i);
        }
    }

    None
}
