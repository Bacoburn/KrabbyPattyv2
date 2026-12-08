pub fn write_log(
    log_start: i32,
    home_blocks: &[i32],
    mut copy: impl FnMut(i32, i32),
) {
    for (index, &home_block) in home_blocks.iter().enumerate() {
        let journal_block = log_start + 1 + index as i32;
        copy(home_block, journal_block);
    }
}
