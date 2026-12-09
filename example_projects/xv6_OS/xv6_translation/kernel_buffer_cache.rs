use core::ffi::c_void;

use super::kernel_inode_io::require;

#[path = "bget.rs"]
#[forbid(unsafe_code)]
mod generated_bget;

#[cfg(xv6_rust_brelse)]
#[path = "brelse.rs"]
#[forbid(unsafe_code)]
mod generated_brelse;

#[cfg(xv6_rust_bread)]
#[path = "bread.rs"]
#[forbid(unsafe_code)]
mod generated_bread;

#[cfg(xv6_rust_bwrite)]
#[path = "bwrite.rs"]
#[forbid(unsafe_code)]
mod generated_bwrite;

extern "C" {
    fn xv6_bcache_step(
        buffer: *mut c_void,
        reverse: i32,
        first: *mut u32,
        second: *mut u32,
    ) -> *mut c_void;

    #[cfg(xv6_rust_bread)]
    fn iderw(buffer: *mut c_void);

    #[cfg(xv6_rust_bwrite)]
    fn xv6_bwrite_submit(buffer: *mut c_void, flags: i32);
}

// These traits copy and compare the pointer. C owns the buffer reference count.
#[derive(Clone, PartialEq, Eq)]
struct Buffer(*mut c_void);

// The caller keeps the C list locked for the lifetime of this traversal.
unsafe fn cache_entries(
    mut next: *mut c_void,
    head: *mut c_void,
    reverse: bool,
) -> impl Iterator<Item = (Buffer, u32, u32)> {
    core::iter::from_fn(move || {
        if next == head {
            return None;
        }
        let buffer = Buffer(next);
        let (mut first, mut second) = (0, 0);
        // SAFETY: The current pointer is a live entry in the locked C list.
        next = unsafe { xv6_bcache_step(next, i32::from(reverse), &mut first, &mut second) };
        Some((buffer, first, second))
    })
}

/// # Safety
/// The C cache spin lock is held, first/last are the endpoints of its list
/// with the given sentinel, and hit is writable for the selected result.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_bget(
    dev: u32,
    blockno: u32,
    head: *mut c_void,
    first: *mut c_void,
    last: *mut c_void,
    hit: *mut i32,
) -> *mut c_void {
    // SAFETY: The traversals and their callbacks run inside the C cache lock.
    let most_recent_first = unsafe { cache_entries(first, head, false) };
    let least_recent_first = unsafe { cache_entries(last, head, true) }
        .map(|(buffer, refs, dirty)| (buffer, refs, dirty != 0));
    match generated_bget::bget(dev, blockno, most_recent_first, least_recent_first) {
        Some((buffer, is_hit)) => {
            // SAFETY: hit belongs to the C caller.
            unsafe { hit.write(i32::from(is_hit)) }
            buffer.0
        }
        None => core::ptr::null_mut(),
    }
}

/// # Safety
/// The cache spin lock is held and move_to_mru is writable.
#[cfg(xv6_rust_brelse)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_brelse(ref_count: u32, move_to_mru: *mut i32) -> u32 {
    let (next, promote) = generated_brelse::brelse(ref_count);
    require(
        next == ref_count.wrapping_sub(1) && promote == (next == 0),
        c"brelse: decrement the reference count and promote only on zero",
    );
    // SAFETY: The destination belongs to the caller holding the lock.
    unsafe { move_to_mru.write(i32::from(promote)) }
    next
}

/// # Safety
/// buffer is live and sleep locked, and flags was read under that lock.
#[cfg(xv6_rust_bread)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_bread(buffer: *mut c_void, flags: i32) {
    let mut submitted = false;
    generated_bread::bread(flags, || {
        require(
            flags & 0x2 == 0,
            c"bread: submit only when B_VALID is clear",
        );
        // SAFETY: The C caller holds the live buffer's sleep lock.
        unsafe { iderw(buffer) }
        submitted = true;
    });
    require(
        flags & 0x2 != 0 || submitted,
        c"bread: invalid buffers must reach IDE before return",
    );
}

/// # Safety
/// buffer is live. locked reflects whether the caller holds its sleep lock.
/// When locked is true, flags was read under that lock.
#[cfg(xv6_rust_bwrite)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_bwrite(buffer: *mut c_void, locked: i32, flags: i32) {
    use super::panic;

    let mut submitted = false;
    let result = generated_bwrite::bwrite(locked != 0, flags, |updated| {
        require(
            locked != 0 && updated == (flags | 0x4),
            c"bwrite: hold the sleep lock and set only the dirty bit",
        );
        // SAFETY: The live buffer stays sleep locked through the synchronous transfer.
        unsafe { xv6_bwrite_submit(buffer, updated) }
        submitted = true;
    });
    if result.is_err() || locked == 0 {
        unsafe { panic(c"bwrite".as_ptr()) }
    }
    require(submitted, c"bwrite: a successful write must submit to IDE");
}

#[no_mangle]
pub extern "C" fn xv6_rust_bget_test() {
    use super::panic;
    use generated_bget::bget;

    let hit = bget(
        2,
        7,
        [(1, 3, 7), (2, 2, 8), (3, 2, 7), (4, 2, 7)].into_iter(),
        core::iter::from_fn(|| -> Option<(u32, u32, bool)> {
            unsafe { panic(c"bget check: searched for a victim despite a cache hit".as_ptr()) }
        }),
    );
    require(
        hit == Some((3, true)),
        c"bget check: match both device and block in MRU order",
    );

    let miss = bget(
        2,
        7,
        [(1, 8, 7), (2, 2, 9)].into_iter(),
        [(5, 0, true), (6, 1, false), (7, 0, false), (8, 0, false)].into_iter(),
    );
    require(
        miss == Some((7, false)),
        c"bget check: evict the first clean zero-reference buffer in LRU order",
    );
    require(
        bget(
            2,
            7,
            core::iter::empty(),
            [(5, 0, true), (6, 1, false)].into_iter(),
        )
        .is_none(),
        c"bget check: dirty or referenced buffers cannot be recycled",
    );
}

#[cfg(xv6_rust_brelse)]
#[no_mangle]
pub extern "C" fn xv6_rust_brelse_test() {
    use generated_brelse::brelse;

    require(
        brelse(1) == (0, true),
        c"brelse check: promote the buffer when its last reference drops",
    );
    require(
        brelse(2) == (1, false) && brelse(0) == (u32::MAX, false),
        c"brelse check: decrement with unsigned arithmetic and promote only on zero",
    );
}

#[cfg(xv6_rust_bread)]
#[no_mangle]
pub extern "C" fn xv6_rust_bread_test() {
    use generated_bread::bread;

    for (flags, expected) in [
        (0, true),
        (0x4, true),
        (0x2, false),
        (0x6, false),
        (i32::MIN | 0x2, false),
    ] {
        let mut called = false;
        bread(flags, || called = true);
        require(
            called == expected,
            c"bread check: issue a transfer exactly when B_VALID is clear",
        );
    }
}

#[cfg(xv6_rust_bwrite)]
#[no_mangle]
pub extern "C" fn xv6_rust_bwrite_test() {
    use super::panic;
    use generated_bwrite::bwrite;

    let refused = bwrite(false, 0x2, |_| unsafe {
        panic(c"bwrite check: submitted an unlocked buffer".as_ptr())
    });
    require(
        refused.is_err(),
        c"bwrite check: reject submission without the sleep lock",
    );
    for (flags, expected) in [(0, 0x4), (0x2, 0x6), (0x6, 0x6), (i32::MIN, i32::MIN | 0x4)] {
        let mut submitted = None;
        let result = bwrite(true, flags, |updated| submitted = Some(updated));
        require(
            result.is_ok() && submitted == Some(expected),
            c"bwrite check: submit once with B_DIRTY set and preserve the other flags",
        );
    }
}
