pub fn lapicid(
    present: bool,
    read_id: impl FnOnce() -> u32,
) -> i32 {
    if !present {
        return 0;
    }
    (read_id() >> 24) as i32
}
