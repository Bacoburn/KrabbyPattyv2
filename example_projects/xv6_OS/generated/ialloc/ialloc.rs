pub fn ialloc<T>(
    ninodes: u32,
    mut try_inode: impl FnMut(u32) -> Option<T>,
) -> Option<T> {
    // Inode 0 is reserved; valid range is [1, ninodes)
    if ninodes <= 1 {
        return None;
    }

    for inum in 1..ninodes {
        if let Some(result) = try_inode(inum) {
            return Some(result);
        }
    }

    None
}

pub fn initialize_inode(current_type: i16, kind: i16) -> Option<[u8; 64]> {
    if current_type != 0 {
        return None;
    }

    let mut buf = [0u8; 64];
    buf[0..2].copy_from_slice(&kind.to_le_bytes());
    Some(buf)
}
