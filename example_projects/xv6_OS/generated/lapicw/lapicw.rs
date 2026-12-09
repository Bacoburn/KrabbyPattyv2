pub fn lapicw(
    index: u32,
    value: u32,
    write: impl FnOnce(u32, u32),
    read: impl FnOnce(u32) -> u32,
) {
    write(index, value);
    let _ = read(8);
}
