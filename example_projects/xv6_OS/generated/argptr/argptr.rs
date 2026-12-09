pub fn argptr(address: i32, length: i32, limit: u32) -> bool {
    let start: u32 = address as u32;
    
    if length < 0 {
        return false;
    }
    
    if start >= limit {
        return false;
    }
    
    let length_u32: u32 = length as u32;
    match start.checked_add(length_u32) {
        Some(end) if end > limit => false,
        None => false,
        _ => true,
    }
}
