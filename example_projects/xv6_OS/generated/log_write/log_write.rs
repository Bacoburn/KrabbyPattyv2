pub fn log_write(blocks: &[i32], block: i32, flags: i32) -> (usize, i32) {
    let mut i: usize = 0;
    let len = blocks.len();
    
    // Search for block in blocks[0..len)
    while i < len {
        if blocks[i] == block {
            break;
        }
        i += 1;
    }
    
    // Return index where block was found (or would be appended)
    // and flags with B_DIRTY set
    (i, flags | 0x4)
}
