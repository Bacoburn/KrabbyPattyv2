pub fn skipelem(path: &[u8], name: &mut [u8; 14]) -> Option<usize> {
    const DIRSIZ: usize = 14;

    // Step 1: Skip leading slashes
    let mut i = 0usize;
    while i < path.len() && path[i] == b'/' {
        i += 1;
    }

    // Step 2: If at NUL (end of path), return None
    if i >= path.len() || path[i] == 0u8 {
        return None;
    }

    // Step 3: Locate component start and end
    let s = i;
    while i < path.len() && path[i] != b'/' && path[i] != 0u8 {
        i += 1;
    }
    let end = i;
    let len = end - s;

    // Step 4: Copy into name
    if len >= DIRSIZ {
        name[..DIRSIZ].copy_from_slice(&path[s..s + DIRSIZ]);
    } else {
        name[..len].copy_from_slice(&path[s..end]);
        name[len] = 0u8;
    }

    // Step 5: Skip trailing slashes
    while i < path.len() && path[i] == b'/' {
        i += 1;
    }

    // Step 6: Return offset (i = 0..=path.len(); i=path.len() is valid if last char was NUL)
    Some(i)
}
