pub fn dirlink(
    size: u32,
    name: &[u8; 14],
    inum: u32,
    already_exists: bool,
    mut read_inum: impl FnMut(u32) -> Option<u16>,
) -> Result<Option<(u32, [u8; 16])>, ()> {
    // If name already exists, return immediately without any I/O
    if already_exists {
        return Ok(None);
    }

    // Iterate through directory slots (16-byte entries)
    let mut off: u32 = 0;
    while off < size {
        // Attempt to read the inode number at this offset
        match read_inum(off) {
            Some(low16) => {
                // If inum is zero, we found a free slot
                if low16 == 0 {
                    break;
                }
                // Otherwise continue scanning
            }
            None => {
                // Short read indicates I/O failure
                return Err(());
            }
        }
        // Move to next slot
        off = off.wrapping_add(16);
    }

    // Construct the directory entry: low 16 bits of inum (LE) + name
    let inum16 = (inum as u16).to_le();
    let mut entry = [0u8; 16];
    entry[0] = inum16 as u8;
    entry[1] = (inum16 >> 8) as u8;
    entry[2..16].copy_from_slice(name);

    // Return the offset and encoded entry
    Ok(Some((off, entry)))
}
