pub fn sys_write(
    lookup: impl FnOnce() -> bool,
    count: impl FnOnce() -> Option<i32>,
    check_buffer: impl FnOnce(i32) -> bool,
) -> Option<i32> {
    if !lookup() {
        return None;
    }
    
    let n = count()?;
    
    if !check_buffer(n) {
        return None;
    }
    
    Some(n)
}
