pub fn lapicinit(present: bool, mut read: impl FnMut(u32) -> u32, mut write: impl FnMut(u32, u32)) {
    if !present {
        return;
    }
    for (index, value) in [
        (60, 0x13f),
        (248, 0x0b),
        (200, 0x20020),
        (224, 10_000_000),
        (212, 0x10000),
        (216, 0x10000),
    ] {
        write(index, value);
    }
    if ((read(12) >> 16) & 0xff) >= 4 {
        write(208, 0x10000);
    }
    for (index, value) in [
        (220, 51),
        (160, 0),
        (160, 0),
        (44, 0),
        (196, 0),
        (192, 0x88500),
    ] {
        write(index, value);
    }
    while read(192) & 0x1000 != 0 {}
    write(32, 0);
}
