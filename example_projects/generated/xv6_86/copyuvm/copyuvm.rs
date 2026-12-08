pub fn copyuvm(entry: u32) -> Option<(u32, u32)> {
    if entry & 0x1 == 0 {
        None
    } else {
        Some((entry & !0xFFF_u32, entry & 0xFFF_u32))
    }
}
