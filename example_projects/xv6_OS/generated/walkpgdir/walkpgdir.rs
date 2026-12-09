pub fn walkpgdir(va: u32) -> (u32, u32) {
    let pd_index = (va >> 22) & 0x3FF;
    let pt_index = (va >> 12) & 0x3FF;
    (pd_index, pt_index)
}
