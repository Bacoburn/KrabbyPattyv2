pub fn popcli(depth: i32, saved: i32) -> Option<(i32, bool)> {
    if depth <= 0 {
        return None;
    }
    
    let new_depth = depth - 1;
    let enable = (new_depth == 0) && (saved != 0);
    
    Some((new_depth, enable))
}
