pub fn loaduvm(address: u32, size: u32) -> Option<(u32, u32)> {
    if address & 0xFFF != 0 {
        None
    } else {
        let aligned_size = size & !0xFFF_u32;
        let remainder = size & 0xFFF_u32;
        Some((aligned_size, remainder))
    }
}
