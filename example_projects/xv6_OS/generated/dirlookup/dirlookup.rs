pub fn dirlookup<F>(
    size: u32,
    name: &[u8; 14],
    mut read_entry: F,
) -> Result<Option<(u32, u16)>, ()>
where
    F: FnMut(u32) -> Option<(u16, [u8; 14])>,
{
    let mut off: u32 = 0;
    
    while off < size {
        let (inum, entry_name) = match read_entry(off) {
            Some(e) => e,
            None => return Err(()),
        };
        
        if inum == 0 {
            off = off.wrapping_add(16);
            continue;
        }
        
        if namecmp(name, &entry_name) == 0 {
            return Ok(Some((off, inum)));
        }
        
        off = off.wrapping_add(16);
    }
    
    Ok(None)
}
