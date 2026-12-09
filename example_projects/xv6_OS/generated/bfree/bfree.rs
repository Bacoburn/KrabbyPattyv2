pub fn bfree(bitmap_byte: u8, bit: u32) -> Option<u8> {
    // Validate bit index: must be in [0, 7]
    if bit >= 8 {
        return None;
    }
    
    // Compute mask: 1 << bit (LSB = bit 0)
    let mask = 1u8 << (bit as u8);
    
    // Check if the bit is already clear
    if (bitmap_byte & mask) == 0 {
        return None;
    }
    
    // Clear the bit and return the new byte
    Some(bitmap_byte & !mask)
}
