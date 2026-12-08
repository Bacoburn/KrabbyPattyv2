pub fn growproc(current: u32, delta: i32) -> (i32, u32) {
    let direction = if delta > 0 { 1 } else if delta < 0 { -1 } else { 0 };
    let target = current.wrapping_add(delta as u32);
    (direction, target)
}
