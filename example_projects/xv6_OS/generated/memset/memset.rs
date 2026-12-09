pub fn memset(address: usize, value: i32, count: usize) -> Option<(u32, usize)> {
    // Check alignment: both address and count must be multiples of 4
    if (address & 3) != 0 || (count & 3) != 0 {
        return None;
    }

    // Extract low 8 bits of value as u8, then broadcast to all bytes of u32
    let byte = (value as u8) as u32;
    let word = byte | (byte << 8) | (byte << 16) | (byte << 24);

    // Compute number of 32-bit words
    let words = count / 4;

    Some((word, words))
}
