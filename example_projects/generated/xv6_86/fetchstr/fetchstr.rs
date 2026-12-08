pub fn fetchstr(
    start: u32,
    limit: u32,
    publish: impl FnOnce(),
    mut read: impl FnMut(u32) -> u8,
) -> i32 {
    // Bounds check: if start >= limit, return -1 without calling callbacks
    if start >= limit {
        return -1;
    }

    // Call publish once before any byte read
    publish();

    // Scan from start to limit - 1 for NUL terminator
    let mut addr = start;
    while addr < limit {
        let byte = read(addr);
        if byte == 0 {
            // Return count of bytes before the NUL terminator
            return (addr - start) as i32;
        }
        addr += 1;
    }

    // No NUL found in range
    -1
}
