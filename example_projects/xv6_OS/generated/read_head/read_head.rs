pub fn read_head(header: &[u8; 124], blocks: &mut [i32; 30]) -> Option<usize> {
    // Decode count from bytes 0..4 as signed little-endian i32
    let count_raw = i32::from_le_bytes([header[0], header[1], header[2], header[3]]);
    
    // Validate count: must be non-negative and at most 30
    if count_raw < 0 || count_raw > 30 {
        return None;
    }
    
    let count = count_raw as usize;
    
    // Decode each block entry at offset 4 + 4*i
    for i in 0..count {
        let offset = 4 + 4 * i;
        let block_bytes = [
            header[offset],
            header[offset + 1],
            header[offset + 2],
            header[offset + 3],
        ];
        blocks[i] = i32::from_le_bytes(block_bytes);
    }
    
    Some(count)
}
