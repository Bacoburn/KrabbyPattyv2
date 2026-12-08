pub fn uartputc(
    present: bool,
    byte: i32,
    mut status: impl FnMut() -> u8,
    mut delay: impl FnMut(),
    write: impl FnOnce(i32),
) {
    if !present {
        return;
    }

    for _ in 0..128 {
        if status() & 0x20 != 0 {
            break;
        }
        delay();
    }

    write(byte);
}
