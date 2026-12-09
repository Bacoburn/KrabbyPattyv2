pub fn writei(
    size: u32,
    offset: u32,
    count: u32,
    block_size: u32,
    max_size: u32,
    mut transfer: impl FnMut(u32, u32),
    grow: impl FnOnce(u32),
) -> i32 {
    // Precondition: offset > size → return -1
    if offset > size {
        return -1;
    }

    // Precondition: check overflow on offset + count
    let end = match offset.checked_add(count) {
        Some(v) => v,
        None => return -1,
    };

    // Precondition: end > max_size → return -1
    if end > max_size {
        return -1;
    }

    // Fast path for zero-length write
    if count == 0 {
        return 0;
    }

    // Perform the transfers via the provided helper
    transfer_inode_blocks(offset, count, block_size, |buf_off, len| {
        transfer(buf_off, len);
    });

    // Grow only if the write extended the file
    if end > size {
        grow(end);
    }

    count as i32
}
