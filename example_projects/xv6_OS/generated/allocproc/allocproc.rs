pub fn allocproc(slots: usize, mut unused: impl FnMut(usize) -> bool) -> Option<usize> {
    if slots == 0 {
        return None;
    }
    
    for i in 0..slots {
        if unused(i) {
            return Some(i);
        }
    }
    
    None
}
