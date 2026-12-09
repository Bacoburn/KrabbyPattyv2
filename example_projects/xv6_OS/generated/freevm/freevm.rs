pub fn freevm(entry: u32) -> Option<u32> {
    if entry & 0x001 == 0 {
        None
    } else {
        Some(entry & !0xFFF_u32)
    }
}
