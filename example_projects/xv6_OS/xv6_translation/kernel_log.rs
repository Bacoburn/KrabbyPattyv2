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

#[cfg(xv6_rust_log_write)]
#[path = "log_write.rs"]
#[forbid(unsafe_code)]
mod generated_log_write;

#[cfg(xv6_rust_begin_op)]
#[path = "begin_op.rs"]
#[forbid(unsafe_code)]
mod generated_begin_op;

#[cfg(xv6_rust_end_op)]
#[path = "end_op.rs"]
#[forbid(unsafe_code)]
mod generated_end_op;

#[cfg(xv6_rust_commit)]
#[path = "commit.rs"]
#[forbid(unsafe_code)]
mod generated_commit;

#[cfg(xv6_rust_recover_from_log)]
#[path = "recover_from_log.rs"]
#[forbid(unsafe_code)]
mod generated_recover_from_log;

#[cfg(xv6_rust_initlog)]
#[path = "initlog.rs"]
#[forbid(unsafe_code)]
mod generated_initlog;

#[cfg(xv6_rust_commit)]
const LOG_PLAN_SIZE: usize = 5;

// Discriminants match the C journal plan executor.
#[cfg(xv6_rust_commit)]
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum LogAction {
    Stop = 0,
    WriteLog = 1,
    WriteHead = 2,
    InstallTrans = 3,
    ClearCount = 4,
    #[cfg(xv6_rust_recover_from_log)]
    ReadHead = 5,
    #[cfg(xv6_rust_initlog)]
    InitLock = 6,
    #[cfg(xv6_rust_initlog)]
    LoadGeometry = 7,
    #[cfg(xv6_rust_initlog)]
    Recover = 8,
}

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
        c"log: invalid active block count",
    );
    &blocks[..count as usize]
}

/// # Safety
/// C holds the log lock, blocks points to the live journal array, and
/// updated_flags points to an exclusive output separate from that array.
#[cfg(xv6_rust_log_write)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_log_write(
    blocks: *const [i32; LOG_CAPACITY],
    count: i32,
    block: u32,
    flags: i32,
    updated_flags: *mut i32,
) -> i32 {
    let blocks = active_blocks(unsafe { &*blocks }, count);
    let (slot, flags) = generated_log_write::log_write(blocks, block as i32, flags);
    require(
        slot <= blocks.len() && slot < LOG_CAPACITY,
        c"log_write: invalid block slot",
    );
    unsafe { *updated_flags = flags };
    slot as i32
}

#[cfg(xv6_rust_begin_op)]
#[no_mangle]
pub extern "C" fn xv6_rust_begin_op(
    committing: i32,
    logged: i32,
    outstanding: i32,
    max_op_blocks: i32,
    log_capacity: i32,
) -> i32 {
    generated_begin_op::begin_op(
        committing != 0,
        logged,
        outstanding,
        max_op_blocks,
        log_capacity,
    )
    .unwrap_or(-1)
}

/// # Safety
/// C holds the log lock and outstanding points to its live, exclusive count.
#[cfg(xv6_rust_end_op)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_end_op(outstanding: *mut i32, committing: i32) -> i32 {
    let Some((remaining, do_commit)) =
        generated_end_op::end_op(unsafe { *outstanding }, committing != 0)
    else {
        return -1;
    };
    unsafe { *outstanding = remaining };
    i32::from(do_commit)
}

/// # Safety
/// plan points to an exclusive output array of LOG_PLAN_SIZE bytes.
#[cfg(xv6_rust_commit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_commit(count: i32, plan: *mut [u8; LOG_PLAN_SIZE]) {
    let actions = generated_commit::commit(count);
    unsafe { plan.write(actions.map(|action| action as u8)) };
}

/// # Safety
/// plan points to an exclusive output array of LOG_PLAN_SIZE bytes.
#[cfg(xv6_rust_recover_from_log)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_recover_from_log(plan: *mut [u8; LOG_PLAN_SIZE]) {
    let actions = generated_recover_from_log::recover_from_log();
    unsafe { plan.write(actions.map(|action| action as u8)) };
}

/// # Safety
/// plan points to an exclusive output array of LOG_PLAN_SIZE bytes.
#[cfg(xv6_rust_initlog)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_initlog(
    header_bytes: u32,
    block_bytes: u32,
    plan: *mut [u8; LOG_PLAN_SIZE],
) -> i32 {
    let Some(actions) = generated_initlog::initlog(header_bytes, block_bytes) else {
        return 0;
    };
    unsafe { plan.write(actions.map(|action| action as u8)) };
    1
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

#[cfg(xv6_rust_log_write)]
#[no_mangle]
pub extern "C" fn xv6_rust_log_write_test() {
    use generated_log_write::log_write;

    let blocks = [40, -2, 7, 40];
    require(
        log_write(&blocks, 40, 0x42) == (0, 0x46)
            && log_write(&blocks, -2, 0x06) == (1, 0x06)
            && log_write(&blocks, 9, 0x02) == (4, 0x06)
            && log_write(&[], 9, 0) == (0, 0x04),
        c"log_write check: reuse the first match or append, and set only B_DIRTY",
    );
}

#[cfg(xv6_rust_begin_op)]
#[no_mangle]
pub extern "C" fn xv6_rust_begin_op_test() {
    use generated_begin_op::begin_op;

    require(
        begin_op(true, 0, 0, 10, 30).is_none()
            && begin_op(false, 11, 1, 10, 30).is_none()
            && begin_op(false, 10, 1, 10, 30) == Some(2)
            && begin_op(false, 0, 0, 10, 30) == Some(1)
            && begin_op(false, 3, 2, 4, 15) == Some(3),
        c"begin_op check: wait during commit or over capacity, and admit exact capacity",
    );
}

#[cfg(xv6_rust_end_op)]
#[no_mangle]
pub extern "C" fn xv6_rust_end_op_test() {
    use generated_end_op::end_op;

    require(
        end_op(3, false) == Some((2, false))
            && end_op(1, false) == Some((0, true))
            && end_op(1, true).is_none(),
        c"end_op check: commit only after the last operation and reject an active commit",
    );
}

#[cfg(xv6_rust_commit)]
#[no_mangle]
pub extern "C" fn xv6_rust_commit_test() {
    use generated_commit::commit;
    use LogAction::*;

    require(
        commit(0) == [Stop; LOG_PLAN_SIZE] && commit(-1) == [Stop; LOG_PLAN_SIZE],
        c"commit check: an empty log has no disk actions",
    );
    for count in 1..=LOG_CAPACITY as i32 {
        require(
            commit(count) == [WriteLog, WriteHead, InstallTrans, ClearCount, WriteHead],
            c"commit check: write log, publish header, install data, then clear and persist the count",
        );
    }
}

#[cfg(xv6_rust_recover_from_log)]
#[no_mangle]
pub extern "C" fn xv6_rust_recover_from_log_test() {
    use LogAction::*;

    require(
        generated_recover_from_log::recover_from_log()
            == [ReadHead, InstallTrans, ClearCount, WriteHead, Stop],
        c"recover_from_log check: read the header and replay before clearing the count",
    );
}

#[cfg(xv6_rust_initlog)]
#[no_mangle]
pub extern "C" fn xv6_rust_initlog_test() {
    use generated_initlog::initlog;
    use LogAction::*;

    let plan = Some([InitLock, LoadGeometry, Recover, Stop, Stop]);
    require(
        initlog(124, 512) == plan
            && initlog(255, 256) == plan
            && initlog(256, 256).is_none()
            && initlog(257, 256).is_none(),
        c"initlog check: reject a header at least as large as a block and recover after geometry",
    );
}
