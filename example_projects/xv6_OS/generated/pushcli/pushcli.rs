pub fn pushcli(depth: i32, saved: i32, previous: i32) -> (i32, i32) {
    let new_depth = depth.wrapping_add(1);
    let new_saved = if depth == 0 { previous } else { saved };
    (new_depth, new_saved)
}
