pub fn argfd(
    fd: i32,
    slots: usize,
    occupied: impl FnOnce(usize) -> bool,
) -> Option<usize> {
    if fd < 0 {
        return None;
    }
    
    let idx = fd as usize;
    if idx >= slots {
        return None;
    }
    
    if occupied(idx) {
        Some(idx)
    } else {
        None
    }
}
