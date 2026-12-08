pub fn picinit(mut write: impl FnMut(u16, u8)) {
    write(0x21, 0xff);
    write(0xa1, 0xff);
}
