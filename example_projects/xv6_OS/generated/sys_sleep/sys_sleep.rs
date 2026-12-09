pub fn sys_sleep(start: u32, now: u32, requested: i32) -> bool {
    now.wrapping_sub(start) < requested as u32
}
