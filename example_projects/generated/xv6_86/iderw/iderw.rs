pub fn iderw(locked: bool, flags: u32, device: u32, has_second_disk: bool) -> i32 {
    const VALID: u32 = 0x2;
    const DIRTY: u32 = 0x4;

    if !locked {
        return 1;
    }
    if flags & (VALID | DIRTY) == VALID {
        return 2;
    }
    if device != 0 && !has_second_disk {
        return 3;
    }
    0
}
