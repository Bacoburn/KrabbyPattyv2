pub fn isdirempty(
    size: u32,
    mut read_inum: impl FnMut(u32) -> Option<u16>,
) -> Result<bool, ()> {
    // Skip if size <= 32 (no entries beyond '.' and '..')
    if size <= 32 {
        return Ok(true);
    }

    // Iterate through directory entries starting at offset 32, step 16
    let mut offset: u32 = 32;
    while offset < size {
        match read_inum(offset) {
            Some(0) => {
                // Unused slot; continue to next slot
                offset = offset.checked_add(16).expect("offset overflow");
            }
            Some(_) => {
                // Live entry found; directory is not empty
                return Ok(false);
            }
            None => {
                // Short read; signal error
                return Err(());
            }
        }
    }

    // All visited slots were unused
    Ok(true)
}
