pub fn kbdgetc(
    data: u8,
    mut shift: u32,
    shiftcode: &[u8; 256],
    togglecode: &[u8; 256],
    lookup: impl FnOnce(u8, u8) -> u8,
) -> (u32, u8) {
    if data == 0xe0 {
        return (shift | 64, 0);
    }
    let escaped = shift & 64 != 0;
    if data & 0x80 != 0 {
        let index = if escaped { data } else { data & 0x7f };
        return (shift & !(u32::from(shiftcode[index as usize]) | 64), 0);
    }
    let index = if escaped { data | 0x80 } else { data };
    shift &= !64;
    shift |= u32::from(shiftcode[index as usize]);
    shift ^= u32::from(togglecode[index as usize]);
    let mut byte = lookup((shift & 3) as u8, index);
    if shift & 8 != 0 && byte.is_ascii_alphabetic() {
        byte ^= 32;
    }
    (shift, byte)
}
