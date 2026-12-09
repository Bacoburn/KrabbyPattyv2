pub fn strlen(mut read: impl FnMut(usize) -> u8) -> usize {
    let mut i = 0;
    loop {
        if read(i) == 0 {
            break;
        }
        i += 1;
    }
    i
}
