pub fn filealloc(
    slots: usize,
    mut ref_at: impl FnMut(usize) -> i32,
) -> Option<usize> {
    if slots == 0 {
        return None;
    }
    
    for i in 0..slots {
        if ref_at(i) == 0 {
            return Some(i);
        }
    }
    
    None
}
