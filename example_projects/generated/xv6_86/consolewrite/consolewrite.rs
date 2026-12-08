pub fn consolewrite(
    count: i32,
    mut read: impl FnMut(usize) -> u8,
    mut emit: impl FnMut(i32),
) -> i32 {
    if count <= 0 {
        return count;
    }
    
    let count_usize = count as usize;
    for i in 0..count_usize {
        let byte = read(i);
        emit(byte as i32);
    }
    
    count
}
