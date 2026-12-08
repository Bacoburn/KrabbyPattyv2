pub fn seginit(mut write: impl FnMut(usize, u8, u8)) {
    write(1, 0x0A, 0);
    write(2, 0x02, 0);
    write(3, 0x0A, 3);
    write(4, 0x02, 3);
}
