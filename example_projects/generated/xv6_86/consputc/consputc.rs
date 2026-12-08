pub fn consputc(character: i32, mut serial: impl FnMut(i32), display: impl FnOnce(i32)) {
    if character == 0x100 {
        serial(8);
        serial(32);
        serial(8);
    } else {
        serial(character);
    }
    display(character);
}
