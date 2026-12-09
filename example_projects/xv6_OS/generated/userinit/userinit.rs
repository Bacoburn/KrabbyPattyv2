pub fn userinit(
    page_size: u32,
    user_code: u16,
    user_data: u16,
    privilege: u16,
    interrupts: u32,
) -> (u16, u16, u32, u32, u32) {
    let cs = (user_code << 3) | (privilege as u16 & 0x3);
    let ds = (user_data << 3) | (privilege as u16 & 0x3);
    
    (cs, ds, interrupts, page_size, 0)
}
