pub fn deallocuvm(address: u32, has_table: bool) -> u32 {
    if has_table {
        address.wrapping_add(4096)
    } else {
        (address & !0x003f_ffff_u32).wrapping_add(0x0040_0000)
    }
}
