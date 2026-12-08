pub fn binit(
    count: usize,
    init_cache: impl FnOnce(),
    mut init_buffer: impl FnMut(usize),
) {
    // Call init_cache exactly once, even if count is zero
    init_cache();
    
    // Initialize buffers in ascending order: 0, 1, ..., count-1
    for i in 0..count {
        init_buffer(i);
    }
}
