pub fn cprintf(
    mut read: impl FnMut() -> u8,
    mut put: impl FnMut(u8),
    mut print_integer: impl FnMut(u32, bool),
    mut print_string: impl FnMut(),
) {
    loop {
        let byte = read();
        if byte == 0 {
            break;
        }
        if byte != b'%' {
            put(byte);
            continue;
        }
        let spec = read();
        if spec == 0 {
            break;
        }
        match spec {
            b'd' => print_integer(10, true),
            b'x' | b'p' => print_integer(16, false),
            b's' => print_string(),
            b'%' => put(b'%'),
            _ => {
                put(b'%');
                put(spec);
            }
        }
    }
}
