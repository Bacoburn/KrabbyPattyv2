pub fn bread(flags: i32, transfer: impl FnOnce()) {
    const B_VALID: i32 = 0x2;
    if (flags & B_VALID) == 0 {
        transfer();
    }
}
