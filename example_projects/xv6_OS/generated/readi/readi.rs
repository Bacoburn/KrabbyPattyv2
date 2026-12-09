use core::cmp::min;

pub fn readi(
    size: u32,
    offset: u32,
    count: u32,
    block_size: u32,
    mut transfer: impl FnMut(u32, u32),
) -> i32 {
    if offset > size {
        return -1;
    }

    if offset.checked_add(count).is_none() {
        return -1;
    }

    let remaining = size.saturating_sub(offset);
    let mut count = if count > remaining { remaining } else { count };

    transfer_inode_blocks(offset, count, block_size, |dst_off, len| {
        transfer(dst_off, len);
    });

    count as i32
}

pub fn transfer_inode_blocks(
    offset: u32,
    mut count: u32,
    block_size: u32,
    mut transfer: impl FnMut(u32, u32),
) {
    let mut copied: u32 = 0;

    while count > 0 {
        let pos_in_block = (offset + copied) % block_size;
        let length = min(count, block_size - pos_in_block);
        
        transfer(copied, length);
        
        copied += length;
        count -= length;
    }
}
