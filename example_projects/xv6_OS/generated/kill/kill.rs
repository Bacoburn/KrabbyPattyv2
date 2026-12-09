pub fn kill(
    slots: usize,
    target: i32,
    mut process: impl FnMut(usize) -> (i32, bool),
) -> Option<(usize, bool)> {
    for index in 0..slots {
        let (pid, is_sleeping) = process(index);
        if pid == target {
            return Some((index, is_sleeping));
        }
    }
    None
}
