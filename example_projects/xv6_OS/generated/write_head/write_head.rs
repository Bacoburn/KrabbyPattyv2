pub fn write_head(header: &mut [u8; 124], blocks: &[i32; 30], count: usize) -> bool {
    if count > 30 {
        return false;
    }

    let count_i32 = count as i32;
    header[0..4].copy_from_slice(&count_i32.to_le_bytes());

    for i in 0..count {
        let block_le = blocks[i].to_le_bytes();
        let start = 4 + 4 * i;
        header[start..start + 4].copy_from_slice(&block_le);
    }

    true
}
