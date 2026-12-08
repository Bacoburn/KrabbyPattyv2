pub fn consoleread(
    count: i32,
    mut pop: impl FnMut() -> Option<u8>,
    mut undo_eof: impl FnOnce(),
    mut store: impl FnMut(usize, u8),
) -> i32 {
    if count <= 0 {
        return 0;
    }

    let mut n: usize = 0;
    let max_bytes = count as usize;

    while n < max_bytes {
        match pop() {
            None => return -1,
            Some(byte) => {
                if byte == 0x04 { // Control-D (EOF)
                    if n == 0 {
                        return 0;
                    } else {
                        undo_eof();
                        return n as i32;
                    }
                } else if byte == 0x0a { // newline
                    store(n, byte);
                    return (n + 1) as i32;
                } else {
                    store(n, byte);
                    n += 1;
                }
            }
        }
    }

    n as i32
}
