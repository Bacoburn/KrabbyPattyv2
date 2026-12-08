pub fn fetchint(address: u32, limit: u32) -> bool {
    // If limit < 4, there's not enough space for a 4-byte integer
    if limit < 4 {
        return false;
    }
    
    // Compute address + 4 with checked arithmetic to detect overflow
    match address.checked_add(4) {
        None => false, // address + 4 overflowed
        Some(end_address) => end_address <= limit,
    }
}
