pub fn ideinit(
    mut select: impl FnMut(u8),
    mut status: impl FnMut() -> u8,
) -> bool {
    // Select disk 1
    select(0xF0);
    
    let mut found_nonzero = false;
    
    // Poll status up to 1000 times (0..1000)
    for _ in 0..1000 {
        let st = status();
        if st != 0 {
            found_nonzero = true;
            break;
        }
    }
    
    // Always switch back to disk 0
    select(0xE0);
    
    found_nonzero
}
