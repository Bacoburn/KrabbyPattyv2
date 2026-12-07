use super::kernel_inode_io::require;

const LOG_CAPACITY: usize = 30;
const HEADER_BYTES: usize = 4 * (LOG_CAPACITY + 1);

#[path = "read_head.rs"]
#[forbid(unsafe_code)]
mod generated_read_head;

#[cfg(xv6_rust_write_head)]
#[path = "write_head.rs"]
#[forbid(unsafe_code)]
mod generated_write_head;

/// # Safety
/// The caller holds the disk buffer and has exclusive access to the
/// in-memory log header. The two arrays are live and disjoint.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_read_head(
    header: *const [u8; HEADER_BYTES],
    blocks: *mut [i32; LOG_CAPACITY],
) -> i32 {
    // SAFETY: The disk bytes stay readable and the output slots are exclusive.
    let decoded = generated_read_head::read_head(unsafe { &*header }, unsafe { &mut *blocks });
    match decoded {
        Some(count) if count <= LOG_CAPACITY => count as i32,
        _ => -1,
    }
}

/// # Safety
/// The caller holds the disk buffer and supplies the stable in-memory log
/// header. The two arrays are live and disjoint.
#[cfg(xv6_rust_write_head)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_write_head(
    header: *mut [u8; HEADER_BYTES],
    blocks: *const [i32; LOG_CAPACITY],
    count: i32,
) -> i32 {
    // SAFETY: The locked disk header is writable and blocks stay readable.
    i32::from(generated_write_head::write_head(
        unsafe { &mut *header },
        unsafe { &*blocks },
        count as usize,
    ))
}

#[no_mangle]
pub extern "C" fn xv6_rust_read_head_test() {
    use generated_read_head::read_head;

    let mut header = [0xa5; HEADER_BYTES];
    header[..12].copy_from_slice(&[2, 0, 0, 0, 0x78, 0x56, 0x34, 0x12, 0xfe, 0xff, 0xff, 0xff]);
    let mut blocks = [17; LOG_CAPACITY];
    let count = read_head(&header, &mut blocks);
    require(
        count == Some(2) && blocks[..2] == [0x1234_5678, -2] && blocks[2..] == [17; LOG_CAPACITY - 2],
        c"read_head check: decode the count and active little-endian blocks, keeping the untouched slots",
    );

    let before = blocks;
    for (raw_count, expected) in [(0i32, Some(0)), (-1, None), (31, None)] {
        header[..4].copy_from_slice(&raw_count.to_le_bytes());
        require(
            read_head(&header, &mut blocks) == expected && blocks == before,
            c"read_head check: empty or invalid counts must leave all block slots untouched",
        );
    }

    header[..4].copy_from_slice(&(LOG_CAPACITY as i32).to_le_bytes());
    header[HEADER_BYTES - 4..].copy_from_slice(&0x0a0b_0c0di32.to_le_bytes());
    require(
        read_head(&header, &mut blocks) == Some(LOG_CAPACITY)
            && blocks[LOG_CAPACITY - 1] == 0x0a0b_0c0d,
        c"read_head check: decode the final slot when the record is full",
    );
}

#[cfg(xv6_rust_write_head)]
#[no_mangle]
pub extern "C" fn xv6_rust_write_head_test() {
    use generated_write_head::write_head;

    let mut header = [0xa5; HEADER_BYTES];
    let mut blocks = [17; LOG_CAPACITY];
    blocks[..2].copy_from_slice(&[0x1234_5678, -2]);
    let encoded = write_head(&mut header, &blocks, 2);
    require(
        encoded && header[..12] == [2, 0, 0, 0, 0x78, 0x56, 0x34, 0x12, 0xfe, 0xff, 0xff, 0xff]
            && header[12..] == [0xa5; HEADER_BYTES - 12],
        c"write_head check: encode the count and active little-endian blocks, keeping the untouched bytes",
    );

    let before = header;
    require(
        !write_head(&mut header, &blocks, LOG_CAPACITY + 1) && header == before,
        c"write_head check: reject an excessive count without modifying the header",
    );
    require(
        write_head(&mut header, &blocks, 0) && header[..4] == [0; 4] && header[4..] == before[4..],
        c"write_head check: clearing the count preserves all other bytes",
    );

    blocks[LOG_CAPACITY - 1] = 0x0a0b_0c0d;
    require(
        write_head(&mut header, &blocks, LOG_CAPACITY)
            && header[HEADER_BYTES - 4..] == [0x0d, 0x0c, 0x0b, 0x0a],
        c"write_head check: encode the final slot when the record is full",
    );
}
