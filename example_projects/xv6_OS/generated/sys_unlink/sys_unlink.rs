pub fn sys_unlink<T: Copy + Clone>(
    name: &[u8; 14],
    lookup: impl FnOnce() -> Option<(T, i16, bool)>,
    is_empty: impl FnOnce(&T) -> bool,
) -> Result<T, UnlinkError> {
    // Step 1: Reject "." and ".."
    if name[0] == b'.' && (name.len() == 1 || name[1] == 0) {
        return Err(UnlinkError::Rejected);
    }
    if name[0] == b'.' && name[1] == b'.' && (name.len() == 2 || name[2] == 0) {
        return Err(UnlinkError::Rejected);
    }

    // Step 2: Call lookup
    let (target, nlink, is_directory) = match lookup() {
        Some(res) => res,
        None => return Err(UnlinkError::Rejected),
    };

    // Step 3: Check nlink
    if nlink < 1 {
        return Err(UnlinkError::BadLinkCount);
    }

    // Step 4: Directory emptiness check (if applicable)
    if is_directory && !is_empty(&target) {
        return Err(UnlinkError::Rejected);
    }

    // Step 5: Ok(target)
    Ok(target)
}
