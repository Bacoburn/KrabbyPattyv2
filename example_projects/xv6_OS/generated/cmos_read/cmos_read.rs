pub fn cmos_read(
    register: u32,
    out: impl FnOnce(u16, u8),
    delay: impl FnOnce(i32),
    input: impl FnOnce(u16) -> u8,
) -> u32 {
    out(0x70, (register & 0xFF) as u8);
    delay(200);
    let byte = input(0x71);
    byte as u32
}
