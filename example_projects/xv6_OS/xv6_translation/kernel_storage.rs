#[cfg(xv6_rust_initsleeplock)]
use core::ffi::c_char;
use core::{cell::Cell, ffi::c_void};

use super::kernel_inode_io::require;

#[path = "ideintr.rs"]
#[forbid(unsafe_code)]
mod generated_ideintr;

#[cfg(xv6_rust_iderw)]
#[path = "iderw.rs"]
#[forbid(unsafe_code)]
mod generated_iderw;

#[cfg(xv6_rust_binit)]
#[path = "binit.rs"]
#[forbid(unsafe_code)]
mod generated_binit;

#[cfg(xv6_rust_readsb)]
#[path = "readsb.rs"]
#[forbid(unsafe_code)]
mod generated_readsb;

#[cfg(xv6_rust_bzero)]
#[path = "bzero.rs"]
#[forbid(unsafe_code)]
mod generated_bzero;

#[cfg(xv6_rust_iinit)]
#[path = "iinit.rs"]
#[forbid(unsafe_code)]
mod generated_iinit;

#[cfg(xv6_rust_stati)]
#[path = "stati.rs"]
#[forbid(unsafe_code)]
mod generated_stati;

#[cfg(xv6_rust_kinit1)]
#[path = "kinit1.rs"]
#[forbid(unsafe_code)]
mod generated_kinit1;

#[cfg(xv6_rust_kinit2)]
#[path = "kinit2.rs"]
#[forbid(unsafe_code)]
mod generated_kinit2;

#[cfg(xv6_rust_initsleeplock)]
#[path = "initsleeplock.rs"]
#[forbid(unsafe_code)]
mod generated_initsleeplock;

type BufferOperation = unsafe extern "C" fn(*mut c_void);

/// # Safety
/// C holds the IDE lock. A nonnull request is the just-dequeued active
/// buffer. C supplies the read, completion, and queue operations.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_ideintr(
    request: *mut c_void,
    dirty: i32,
    ready: unsafe extern "C" fn() -> i32,
    read: BufferOperation,
    finish: BufferOperation,
    start_next: unsafe extern "C" fn(),
) {
    generated_ideintr::ideintr(
        (!request.is_null()).then_some((request, dirty != 0)),
        || unsafe { ready() != 0 },
        |buffer| unsafe { read(buffer) },
        |buffer| unsafe { finish(buffer) },
        || unsafe { start_next() },
    );
}

#[cfg(xv6_rust_iderw)]
#[no_mangle]
pub extern "C" fn xv6_rust_iderw(
    locked: i32,
    flags: u32,
    device: u32,
    has_second_disk: i32,
) -> i32 {
    let status = generated_iderw::iderw(locked != 0, flags, device, has_second_disk != 0);
    require(
        (0..=3).contains(&status),
        c"iderw: unknown validation result",
    );
    status
}

/// # Safety
/// C supplies one cache initializer and a buffer initializer for indexes
/// below count.
#[cfg(xv6_rust_binit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_binit(
    count: usize,
    init_cache: unsafe extern "C" fn(),
    init_buffer: unsafe extern "C" fn(usize),
) {
    generated_binit::binit(
        count,
        || unsafe { init_cache() },
        |index| {
            require(index < count, c"binit: index outside buffer cache");
            unsafe { init_buffer(index) };
        },
    );
}

/// # Safety
/// block points to the locked buffer's first 28 bytes. output is a
/// writable C superblock with seven consecutive u32 fields.
#[cfg(xv6_rust_readsb)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_readsb(block: *const [u8; 28], output: *mut [u32; 7]) {
    let words = generated_readsb::readsb(unsafe { &*block });
    unsafe { *output = words };
}

/// # Safety
/// C supplies callbacks to load, zero, log, and release one buffer.
#[cfg(xv6_rust_bzero)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_bzero(
    device: u32,
    block: u32,
    load: unsafe extern "C" fn(u32, u32) -> *mut c_void,
    clear: BufferOperation,
    log: BufferOperation,
    release: BufferOperation,
) {
    generated_bzero::bzero(
        || unsafe { load(device, block) },
        |buffer| unsafe { clear(buffer) },
        |buffer| unsafe { log(buffer) },
        |buffer| unsafe { release(buffer) },
    );
}

/// # Safety
/// C can initialize the cache and inode locks below count and read the
/// superblock of the supplied device.
#[cfg(xv6_rust_iinit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_iinit(
    count: usize,
    device: i32,
    init_cache_lock: unsafe extern "C" fn(),
    init_inode_lock: unsafe extern "C" fn(usize),
    read_superblock: unsafe extern "C" fn(i32),
) {
    generated_iinit::iinit(
        count,
        || unsafe { init_cache_lock() },
        |index| {
            require(index < count, c"iinit: index outside inode cache");
            unsafe { init_inode_lock(index) };
        },
        || unsafe { read_superblock(device) },
    );
}

/// # Safety
/// C has a locked inode and supplies writable stat storage. Its callback
/// writes the named fields, allowing the byte alignment used by xv6.
#[cfg(xv6_rust_stati)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_stati(
    device: u32,
    inum: u32,
    kind: i16,
    links: i16,
    size: u32,
    output: *mut c_void,
    store: unsafe extern "C" fn(*mut c_void, i32, u32, i16, i16, u32),
) {
    let (dev, num, typ, nlink, bytes) = generated_stati::stati(device, inum, kind, links, size);
    unsafe { store(output, dev, num, typ, nlink, bytes) };
}

#[cfg(xv6_rust_kinit1)]
type AddPages = unsafe extern "C" fn(*mut c_void, *mut c_void);

/// # Safety
/// C supplies the early mapped page range and the allocator's initializers.
#[cfg(xv6_rust_kinit1)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_kinit1(
    start: *mut c_void,
    end: *mut c_void,
    init_lock: unsafe extern "C" fn(),
    set_locking: unsafe extern "C" fn(i32),
    add_pages: AddPages,
) {
    generated_kinit1::kinit1(
        || unsafe { init_lock() },
        |enabled| unsafe { set_locking(i32::from(enabled)) },
        || unsafe { add_pages(start, end) },
    );
}

/// # Safety
/// C supplies the remaining physical pages and the allocator lock setter.
#[cfg(xv6_rust_kinit2)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_kinit2(
    start: *mut c_void,
    end: *mut c_void,
    add_pages: AddPages,
    set_locking: unsafe extern "C" fn(i32),
) {
    generated_kinit2::kinit2(
        || unsafe { add_pages(start, end) },
        |enabled| unsafe { set_locking(i32::from(enabled)) },
    );
}

/// # Safety
/// C supplies an as-yet unused sleep lock and a name that outlives the lock.
#[cfg(xv6_rust_initsleeplock)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_initsleeplock(
    lock: *mut c_void,
    name: *mut c_char,
    init_spinlock: unsafe extern "C" fn(*mut c_void),
    assign: unsafe extern "C" fn(*mut c_void, *mut c_char, u32, i32),
) {
    generated_initsleeplock::initsleeplock(
        name,
        || unsafe { init_spinlock(lock) },
        |label, locked, pid| unsafe { assign(lock, label, locked, pid) },
    );
}

#[no_mangle]
pub extern "C" fn xv6_rust_ideintr_test() {
    let failure =
        c"ideintr check: only read a ready clean buffer, then finish before starting the next";
    for (request, ready, trace) in [
        (None, true, &[][..]),
        (Some((11, false)), true, &[1, 2, 3, 4][..]),
        (Some((29, false)), false, &[1, 3, 4][..]),
        (Some((42, true)), true, &[3, 4][..]),
        (Some((53, true)), false, &[3, 4][..]),
    ] {
        let next = Cell::new(0);
        let record = |event| {
            let index = next.get();
            require(trace.get(index) == Some(&event), failure);
            next.set(index + 1);
        };
        generated_ideintr::ideintr(
            request,
            || {
                record(1);
                ready
            },
            |buffer| {
                require(request.map(|(token, _)| token) == Some(buffer), failure);
                record(2);
            },
            |buffer| {
                require(request.map(|(token, _)| token) == Some(buffer), failure);
                record(3);
            },
            || record(4),
        );
        require(next.get() == trace.len(), failure);
    }
}

#[cfg(xv6_rust_iderw)]
#[no_mangle]
pub extern "C" fn xv6_rust_iderw_test() {
    let failure =
        c"iderw check: validate the buffer lock, clean valid state, and disk presence in order";
    for (locked, flags, device, second, expected) in [
        (false, 0x2, 3, false, 1),
        (true, 0x82, 1, false, 2),
        (true, 0, 0, false, 0),
        (true, 0x4, 0, false, 0),
        (true, 0x6, 0, false, 0),
        (true, 0x86, 1, false, 3),
        (true, 0x86, 2, false, 3),
        (true, 0x80, 1, true, 0),
        (true, 0x2, 0, true, 2),
    ] {
        require(
            generated_iderw::iderw(locked, flags, device, second) == expected,
            failure,
        );
    }
}

#[cfg(xv6_rust_binit)]
#[no_mangle]
pub extern "C" fn xv6_rust_binit_test() {
    let failure = c"binit check: initialize the cache then every buffer in ascending order";
    for count in [0, 1, 5] {
        let initialized = Cell::new(false);
        let mut next = 0;
        generated_binit::binit(
            count,
            || initialized.set(true),
            |index| {
                require(initialized.get() && index == next && index < count, failure);
                next += 1;
            },
        );
        require(initialized.get() && next == count, failure);
    }
}

#[cfg(xv6_rust_readsb)]
#[no_mangle]
pub extern "C" fn xv6_rust_readsb_test() {
    let failure = c"readsb check: decode seven little-endian words in on-disk order";
    let input = [
        0x01, 0x02, 0x03, 0x04, 0x00, 0x00, 0x00, 0x00, 0xfe, 0x00, 0x00, 0x80, 0xef, 0xcd, 0xab,
        0x90, 0x61, 0x00, 0x00, 0x00, 0x00, 0xbb, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff,
    ];
    require(
        generated_readsb::readsb(&input)
            == [
                0x0403_0201,
                0,
                0x8000_00fe,
                0x90ab_cdef,
                0x61,
                0xbb00,
                u32::MAX,
            ],
        failure,
    );
}

#[cfg(xv6_rust_bzero)]
#[no_mangle]
pub extern "C" fn xv6_rust_bzero_test() {
    let failure = c"bzero check: load, zero, log, and release the same buffer in that order";
    let phase = Cell::new(0);
    let buffer = (28, 91);
    generated_bzero::bzero(
        || {
            require(phase.replace(1) == 0, failure);
            buffer
        },
        |token| require(token == buffer && phase.replace(2) == 1, failure),
        |token| require(token == buffer && phase.replace(3) == 2, failure),
        |token| require(token == buffer && phase.replace(4) == 3, failure),
    );
    require(phase.get() == 4, failure);
}

#[cfg(xv6_rust_iinit)]
#[no_mangle]
pub extern "C" fn xv6_rust_iinit_test() {
    let failure = c"iinit check: set the cache lock, every inode lock, then read the superblock";
    for count in [0, 1, 6] {
        let phase = Cell::new(0usize);
        generated_iinit::iinit(
            count,
            || require(phase.replace(1) == 0, failure),
            |index| {
                require(
                    index < count && phase.replace(index + 2) == index + 1,
                    failure,
                );
            },
            || require(phase.replace(count + 2) == count + 1, failure),
        );
        require(phase.get() == count + 2, failure);
    }
}

#[cfg(xv6_rust_stati)]
#[no_mangle]
pub extern "C" fn xv6_rust_stati_test() {
    let failure = c"stati check: preserve all field widths, signed values, and field order";
    for (device, inum, kind, links, size, expected) in [
        (7, 11, 2, 5, 4097, (7, 11, 2, 5, 4097)),
        (
            u32::MAX,
            0x8000_0000,
            -17,
            -29,
            0,
            (-1, 0x8000_0000, -17, -29, 0),
        ),
        (0, 0, 0, i16::MIN, u32::MAX, (0, 0, 0, i16::MIN, u32::MAX)),
    ] {
        require(
            generated_stati::stati(device, inum, kind, links, size) == expected,
            failure,
        );
    }
}

#[cfg(xv6_rust_kinit1)]
#[no_mangle]
pub extern "C" fn xv6_rust_kinit1_test() {
    let failure = c"kinit1 check: initialize the lock, disable locking, and then add early pages";
    let phase = Cell::new(0);
    generated_kinit1::kinit1(
        || require(phase.replace(1) == 0, failure),
        |enabled| require(!enabled && phase.replace(2) == 1, failure),
        || require(phase.replace(3) == 2, failure),
    );
    require(phase.get() == 3, failure);
}

#[cfg(xv6_rust_kinit2)]
#[no_mangle]
pub extern "C" fn xv6_rust_kinit2_test() {
    let failure = c"kinit2 check: add all remaining pages before enabling locking";
    let phase = Cell::new(0);
    generated_kinit2::kinit2(
        || require(phase.replace(1) == 0, failure),
        |enabled| require(enabled && phase.replace(2) == 1, failure),
    );
    require(phase.get() == 2, failure);
}

#[cfg(xv6_rust_initsleeplock)]
#[no_mangle]
pub extern "C" fn xv6_rust_initsleeplock_test() {
    let failure = c"initsleeplock check: initialize the inner lock before setting the name and clearing owner state";
    for name in [None, Some((13, 24))] {
        let phase = Cell::new(0);
        generated_initsleeplock::initsleeplock(
            name,
            || require(phase.replace(1) == 0, failure),
            |label, locked, pid| {
                require(
                    phase.replace(2) == 1 && label == name && locked == 0 && pid == 0,
                    failure,
                );
            },
        );
        require(phase.get() == 2, failure);
    }
}
