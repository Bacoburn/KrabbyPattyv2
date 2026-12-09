/// Returns (new_ref_count, should_move_to_mru)
pub fn brelse(ref_count: u32) -> (u32, bool) {
    let new_count = ref_count.wrapping_sub(1);
    (new_count, new_count == 0)
}
