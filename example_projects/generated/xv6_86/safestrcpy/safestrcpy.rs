pub fn safestrcpy(
    count: i32,
    mut read: impl FnMut(usize) -> u8,
    mut write: impl FnMut(usize, u8),
) {
    if count <= 0 {
        return;
    }
    
    // For count == 1, write null terminator at index 0 without reading
    if count == 1 {
        write(0, 0);
        return;
    }
    
    // Copy at most count - 1 bytes, including first NUL if encountered
    let max_bytes = (count - 1) as usize;
    let mut i = 0;
    
    while i < max_bytes {
        let byte = read(i);
        write(i, byte);
        if byte == 0 {
            // Stop copying at the first NUL, but we still need to write a terminator
            // The spec says "write one additional zero at the next index"
            // So if we copied a NUL at position i, we write another NUL at i+1
            write(i + 1, 0);
            return;
        }
        i += 1;
    }
    
    // If we copied max_bytes bytes without encountering NUL, write null terminator
    // at position max_bytes (which is count - 1)
    write(max_bytes, 0);
}
