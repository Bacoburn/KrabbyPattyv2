pub fn inituvm<T: Copy>(
    size: u32,
    allocate: impl FnOnce() -> T,
    clear: impl FnOnce(T),
    map: impl FnOnce(T),
    copy: impl FnOnce(T, u32),
) -> bool {
    if size >= 4096 {
        return false;
    }
    
    let token = allocate();
    clear(token);
    map(token);
    copy(token, size);
    
    true
}
