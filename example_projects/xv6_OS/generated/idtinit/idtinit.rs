pub fn idtinit(base: u32, size: u32) -> [u8; 6] {
    let limit: u16 = (size.wrapping_sub(1)) as u16;
    let mut buf = [0u8; 6];
    buf[0] = (limit & 0xFF) as u8;
    buf[1] = ((limit >> 8) & 0xFF) as u8;
    buf[2] = (base & 0xFF) as u8;
    buf[3] = ((base >> 8) & 0xFF) as u8;
    buf[4] = ((base >> 16) & 0xFF) as u8;
    buf[5] = ((base >> 24) & 0xFF) as u8;
    buf
}
