pub fn install_trans(
    log_start: i32,
    home_blocks: &[i32],
    mut copy: impl FnMut(i32, i32),
) {
    if home_blocks.is_empty() {
        return;
    }

    for idx in 0..home_blocks.len() {
        let index = idx as i32;
        let journal_block = log_start + 1 + index;
        let dest_block = home_blocks[idx];
        copy(journal_block, dest_block);
    }
}
