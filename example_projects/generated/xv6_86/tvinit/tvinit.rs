pub fn tvinit(
    vectors: usize,
    syscall: usize,
    mut write: impl FnMut(usize, bool, u8),
) {
    // Write all kernel interrupt gates in ascending order
    for i in 0..vectors {
        write(i, false, 0);
    }
    
    // Overwrite syscall gate if within bounds
    if syscall < vectors {
        write(syscall, true, 3);
    }
}
