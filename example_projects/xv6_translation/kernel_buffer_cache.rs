use core::ffi::c_void;

use super::kernel_inode_io::require;

#[path = "bget.rs"]
#[forbid(unsafe_code)]
mod generated_bget;

#[cfg(xv6_rust_brelse)]
#[path = "brelse.rs"]
#[forbid(unsafe_code)]
mod generated_brelse;

extern "C" {
    fn xv6_bcache_step(
        buffer: *mut c_void,
        reverse: i32,
        first: *mut u32,
        second: *mut u32,
    ) -> *mut c_void;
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
