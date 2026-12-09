pub fn syscall(
    number: i32,
    slots: usize,
    present: impl FnOnce(usize) -> bool,
) -> Option<usize> {
    if number <= 0 {
        return None;
    }
    
    let idx = number as usize;
    if idx >= slots {
        return None;
    }
    
    if present(idx) {
        Some(idx)
    } else {
        None
    }
}
