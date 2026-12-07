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

#[cfg(xv6_rust_write_log)]
#[path = "write_log.rs"]
#[forbid(unsafe_code)]
mod generated_write_log;

#[cfg(xv6_rust_install_trans)]
#[path = "install_trans.rs"]
#[forbid(unsafe_code)]
mod generated_install_trans;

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

#[cfg(xv6_rust_write_log)]
fn plan_log_copy(
    start: i32,
    blocks: &[i32],
    slots: &mut [i32; LOG_CAPACITY],
    replay: bool,
    schedule: impl FnOnce(&mut dyn FnMut(i32, i32)),
) {
    let mut copied = 0;
    schedule(&mut |source, destination| {
        let (journal, home) = if replay {
            (source, destination)
        } else {
            (destination, source)
        };
        require(
            blocks.get(copied) == Some(&home)
                && start.checked_add(1 + copied as i32) == Some(journal),
            c"log copy: callback must receive source and destination in journal order",
        );
        slots[copied] = journal;
        copied += 1;
    });
    require(
        copied == blocks.len(),
        c"log copy: copy every active block before returning",
    );
}

/// # Safety
/// C owns the active transaction. blocks and slots point to live, disjoint
/// arrays, and slots is exclusive. start and count come from the same journal.
#[cfg(xv6_rust_write_log)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_write_log(
    start: i32,
    blocks: *const [i32; LOG_CAPACITY],
    count: i32,
    slots: *mut [i32; LOG_CAPACITY],
) {
    // SAFETY: The C transaction keeps the input live and owns the output.
    let (blocks, slots) = (unsafe { &*blocks }, unsafe { &mut *slots });
    let blocks = active_blocks(blocks, count);
    plan_log_copy(start, blocks, slots, false, |copy| {
        generated_write_log::write_log(start, blocks, copy)
    });
}

/// # Safety
/// The C caller owns the active commit or boot recovery. blocks and slots
/// point to live, disjoint arrays, and slots is exclusive.
#[cfg(xv6_rust_install_trans)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_install_trans(
    start: i32,
    blocks: *const [i32; LOG_CAPACITY],
    count: i32,
    slots: *mut [i32; LOG_CAPACITY],
) {
    // SAFETY: The C transaction keeps the input live and owns the output.
    let (blocks, slots) = (unsafe { &*blocks }, unsafe { &mut *slots });
    let blocks = active_blocks(blocks, count);
    plan_log_copy(start, blocks, slots, true, |copy| {
        generated_install_trans::install_trans(start, blocks, copy)
    });
}

#[cfg(xv6_rust_write_log)]
fn active_blocks(blocks: &[i32; LOG_CAPACITY], count: i32) -> &[i32] {
    require(
        count >= 0 && count as usize <= LOG_CAPACITY,
        c"log copy: invalid active block count",
    );
    &blocks[..count as usize]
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

#[cfg(xv6_rust_write_log)]
fn check_schedule(
    schedule: impl Fn(&[i32], &mut dyn FnMut(i32, i32)),
    expected: &[(i32, i32); 3],
    failure: &core::ffi::CStr,
) {
    let mut copied = 0;
    schedule(&[40, 7, 33], &mut |source, destination| {
        require(
            expected.get(copied) == Some(&(source, destination)),
            failure,
        );
        copied += 1;
    });
    require(copied == expected.len(), failure);
    schedule(&[], &mut |_, _| require(false, failure));
}

#[cfg(xv6_rust_write_log)]
#[no_mangle]
pub extern "C" fn xv6_rust_write_log_test() {
    check_schedule(
        |blocks, copy| generated_write_log::write_log(10, blocks, copy),
        &[(40, 11), (7, 12), (33, 13)],
        c"write_log check: copy home to journal in order, skipping the header and empty transactions",
    );
}

#[cfg(xv6_rust_install_trans)]
#[no_mangle]
pub extern "C" fn xv6_rust_install_trans_test() {
    check_schedule(
        |blocks, copy| generated_install_trans::install_trans(10, blocks, copy),
        &[(11, 40), (12, 7), (13, 33)],
        c"install_trans check: copy journal to home in order, skipping the header and empty transactions",
    );
}
