pub fn uartgetc(
    present: bool,
    status: impl FnOnce() -> u8,
    read: impl FnOnce() -> u8,
) -> i32 {
    if !present {
        return -1;
    }
    
    let status_byte = status();
    if status_byte & 0x01 == 0 {
        return -1;
    }
    
    read() as i32
}
