use core::ffi::c_void;
use core::slice;

use super::{kernel_inode_io::require, panic};

#[path = "itrunc.rs"]
#[forbid(unsafe_code)]
mod generated_itrunc;

#[cfg(xv6_rust_bfree)]
#[path = "bfree.rs"]
#[forbid(unsafe_code)]
mod generated_bfree;

#[cfg(xv6_rust_balloc)]
#[path = "balloc.rs"]
#[forbid(unsafe_code)]
mod generated_balloc;

extern "C" {
    fn xv6_itrunc_direct(inode: *mut c_void, slot: u32);
    fn xv6_itrunc_release_indirect(inode: *mut c_void);
    fn xv6_itrunc_free(inode: *mut c_void, address: u32);

    #[cfg(xv6_rust_balloc)]
    fn xv6_balloc_page(dev: u32, base: u32, valid: u32, address: *mut u32) -> i32;
}

/// # Safety
/// The caller holds the inode lock and transaction and supplies a readable,
/// disjoint copy of all direct inode addresses.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_itrunc(
    inode: *mut c_void,
    direct: *const u32,
    count: u32,
    has_indirect: i32,
) {
    // SAFETY: The C stack copy stays available and callbacks cannot mutate it.
    let direct = unsafe { slice::from_raw_parts(direct, count as usize) };
    generated_itrunc::itrunc(
        direct,
        has_indirect != 0,
        |slot| {
            require(
                direct
                    .get(slot as usize)
                    .is_some_and(|&address| address != 0),
                c"itrunc: release_direct requires a nonzero direct slot index",
            );
            // SAFETY: C owns the inode lock and verifies the actual slot remains occupied.
            unsafe { xv6_itrunc_direct(inode, slot) }
        },
        || {
            require(has_indirect != 0, c"itrunc: no indirect table to release");
            // SAFETY: The callback is one-shot and C owns the live inode and transaction.
            unsafe { xv6_itrunc_release_indirect(inode) }
        },
    );
}

/// # Safety
/// The caller holds the inode and indirect buffer locks and the transaction.
/// The aligned table contains count entries and is immutable during this call.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_itrunc_indirect(
    inode: *mut c_void,
    entries: *const u32,
    count: u32,
) {
    // SAFETY: The held indirect buffer contains count aligned entries.
    let entries = unsafe { slice::from_raw_parts(entries, count as usize) };
    generated_itrunc::itrunc_indirect(entries, |slot| {
        let address = entries.get(slot as usize).copied().unwrap_or(0);
        require(
            address != 0,
            c"itrunc: release_entry requires a nonzero indirect slot index",
        );
        // SAFETY: The entry comes from the locked indirect table, and freeing its
        // data block accesses the bitmap without mutating the table.
        unsafe { xv6_itrunc_free(inode, address) }
    });
}

#[cfg(xv6_rust_bfree)]
#[no_mangle]
pub extern "C" fn xv6_rust_bfree_byte(bitmap_byte: u8, bit: u32) -> i32 {
    generated_bfree::bfree(bitmap_byte, bit).map_or(-1, i32::from)
}

/// # Safety
/// dev is the filesystem device and the original allocation transaction is
/// active. The supplied total and capacity describe the filesystem bitmap.
#[cfg(xv6_rust_balloc)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_balloc(dev: u32, total: u32, bits_per_page: u32) -> u32 {
    struct Block(u32);

    require(
        bits_per_page > 0,
        c"balloc: bitmap capacity must be positive",
    );
    let result = generated_balloc::balloc(total, bits_per_page, |base, valid| {
        require(
            base < total && base % bits_per_page == 0 && valid == (total - base).min(bits_per_page),
            c"balloc: try_page takes a bitmap-aligned base and its valid bit count",
        );
        let mut address = 0;
        // SAFETY: The C adapter owns the transaction and acquires the correct bitmap block.
        let found = unsafe { xv6_balloc_page(dev, base, valid, &mut address) };
        (found != 0).then_some(Block(address))
    });
    match result {
        Some(block) => block.0,
        None => unsafe { panic(c"balloc: out of blocks".as_ptr()) },
    }
}

/// # Safety
/// The caller holds the bitmap buffer lock and passes length readable bytes.
#[cfg(xv6_rust_balloc)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_balloc_find(
    bitmap: *const u8,
    length: u32,
    valid_bits: u32,
) -> i32 {
    // SAFETY: The C caller keeps the buffer locked and live during the scan.
    let bitmap = unsafe { slice::from_raw_parts(bitmap, length as usize) };
    match generated_balloc::balloc_find(bitmap, valid_bits) {
        Some(bit) => {
            require(
                bit < valid_bits
                    && bitmap
                        .get((bit / 8) as usize)
                        .is_some_and(|&byte| byte & (1 << (bit % 8)) == 0),
                c"balloc: selected bit is outside the valid range or already allocated",
            );
            bit as i32
        }
        None => -1,
    }
}

#[no_mangle]
pub extern "C" fn xv6_rust_itrunc_test() {
    use core::cell::Cell;
    use generated_itrunc::{itrunc, itrunc_indirect};

    let trace = Cell::new(0);
    itrunc(
        &[0, 31, 0, 73],
        true,
        |slot| trace.set(trace.get() * 10 + slot),
        || trace.set(trace.get() * 10 + 9),
    );
    require(
        trace.get() == 139,
        c"itrunc check: release direct slots 1 and 3 before the indirect table",
    );
    itrunc(
        &[0, 0],
        false,
        |_| unsafe { panic(c"itrunc check: released an empty direct slot".as_ptr()) },
        || unsafe { panic(c"itrunc check: tried to release a missing table".as_ptr()) },
    );
    let mut entries = 0;
    itrunc_indirect(&[71, 0, 72], |slot| entries = entries * 10 + slot + 1);
    require(
        entries == 13,
        c"itrunc check: release only indirect slots 0 and 2, in order",
    );
}

#[cfg(xv6_rust_bfree)]
#[no_mangle]
pub extern "C" fn xv6_rust_bfree_test() {
    use generated_bfree::bfree;

    require(
        bfree(0b1010_0101, 2) == Some(0b1010_0001),
        c"bfree check: clear only the specified bit",
    );
    require(
        bfree(0xff, 7) == Some(0x7f) && bfree(0xff, 0) == Some(0xfe),
        c"bfree check: use least-significant-bit-first indexing",
    );
    require(
        bfree(0, 0).is_none() && bfree(0xff, 8).is_none(),
        c"bfree check: reject clear or invalid bits",
    );
}

#[cfg(xv6_rust_balloc)]
#[no_mangle]
pub extern "C" fn xv6_rust_balloc_test() {
    use generated_balloc::{balloc, balloc_find};

    let mut pages = 0;
    let exhausted = balloc(22, 8, |base, valid| {
        require(
            [(0, 8), (8, 8), (16, 6)].get(pages) == Some(&(base, valid)),
            c"balloc check: expected pages (0,8), (8,8), (16,6)",
        );
        pages += 1;
        None::<u32>
    });
    require(
        exhausted.is_none() && pages == 3,
        c"balloc check: visit all pages before reporting exhaustion",
    );
    let chosen = balloc(22, 8, |base, valid| {
        require(
            base == 0 && valid == 8,
            c"balloc check: stop after the first successful page",
        );
        Some(7)
    });
    require(
        chosen == Some(7),
        c"balloc check: return the selected block token",
    );
    require(
        balloc(0, 8, |_, _| -> Option<u32> {
            unsafe { panic(c"balloc check: zero total must skip the bitmap".as_ptr()) }
        })
        .is_none(),
        c"balloc check: an empty bitmap has no allocation",
    );
    require(
        balloc_find(&[0xff, 0b1111_0101], 16) == Some(9),
        c"balloc check: find the first clear bit across byte boundaries",
    );
    require(
        balloc_find(&[0xff, 0xfe], 8).is_none(),
        c"balloc check: ignore free padding outside the valid range",
    );
    require(
        balloc_find(&[0], 9).is_none(),
        c"balloc check: reject a valid bit count larger than the slice",
    );
}
