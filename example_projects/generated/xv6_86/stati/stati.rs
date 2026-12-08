pub fn stati(
    device: u32,
    inum: u32,
    kind: i16,
    links: i16,
    size: u32,
) -> (i32, u32, i16, i16, u32) {
    (device as i32, inum, kind, links, size)
}
