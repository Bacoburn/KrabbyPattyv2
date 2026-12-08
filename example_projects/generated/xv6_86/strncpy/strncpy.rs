pub fn strncpy(
    count: i32,
    mut read: impl FnMut(usize) -> u8,
    mut write: impl FnMut(usize, u8),
) {
    if count <= 0 {
        return;
    }

    let count_usize = count as usize;
    let mut i = 0usize;
    let mut found_null = false;

    while i < count_usize {
        let byte = read(i);
        write(i, byte);
        if byte == 0 {
            found_null = true;
            i += 1;
            break;
        }
        i += 1;
    }

    while i < count_usize {
        write(i, 0);
        i += 1;
    }
}
