pub fn skipelem(path: &[u8], name: &mut [u8; 14]) -> Option<usize> {
    let mut cursor: usize = 0;

    // Skip leading slashes before writing anything to name.
    while cursor < path.len() && path[cursor] == b'/' {
        cursor += 1;
    }

    // Stop at the first NUL: return None and leave all 14 bytes of name unchanged.
    if cursor >= path.len() || path[cursor] == 0 {
        return None;
    }

    // Compute component length by subtracting its start index from cursor.
    let start_index = cursor;
    while cursor < path.len() && path[cursor] != b'/' && path[cursor] != 0 {
        cursor += 1;
    }
    let component_len = cursor - start_index;

    // Compute the name capacity and copy length in local variables before
    // taking a mutable slice of name. Use the same copy length for both slices.
    let capacity = 14usize;
    let copy_len = if component_len >= capacity { capacity } else { component_len };

    name[..copy_len].copy_from_slice(&path[start_index..start_index + copy_len]);

    // For a component shorter than 14 bytes, write one NUL immediately after
    // the copied bytes and leave the rest of name unchanged.
    if component_len < capacity {
        name[copy_len] = 0;
    }

    // Skip slashes after the component.
    while cursor < path.len() && path[cursor] == b'/' {
        cursor += 1;
    }

    // Return Some(index) relative to the original slice; it never points one
    // byte past the terminating NUL.
    Some(cursor)
}

pub fn namecmp(left: &[u8; 14], right: &[u8; 14]) -> i32 {
    let mut i = 0;
    while i < 14 {
        let l = left[i];
        let r = right[i];
        if l != r {
            return i32::from(l) - i32::from(r);
        }
        if l == 0 && r == 0 {
            return 0;
        }
        i += 1;
    }
    0
}
