pub fn idewait(check_error: bool, mut read: impl FnMut() -> u8) -> i32 {
    loop {
        let status = read();
        if (status & 0xC0) == 0x40 {
            if check_error && (status & 0x21) != 0 {
                return -1;
            }
            return 0;
        }
    }
}
