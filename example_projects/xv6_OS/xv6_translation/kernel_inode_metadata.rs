use core::ffi::c_void;

use super::{kernel_inode_io::require, panic};

#[path = "ialloc.rs"]
#[forbid(unsafe_code)]
mod generated_ialloc;

#[cfg(xv6_rust_iupdate)]
#[path = "iupdate.rs"]
#[forbid(unsafe_code)]
mod generated_iupdate;

#[cfg(xv6_rust_ilock)]
#[path = "ilock.rs"]
#[forbid(unsafe_code)]
mod generated_ilock;

#[cfg(xv6_rust_iget)]
#[path = "iget.rs"]
#[forbid(unsafe_code)]
mod generated_iget;

#[cfg(xv6_rust_idup)]
#[path = "idup.rs"]
#[forbid(unsafe_code)]
mod generated_idup;

#[cfg(xv6_rust_iput)]
#[path = "iput.rs"]
#[forbid(unsafe_code)]
mod generated_iput;

extern "C" {
    fn xv6_ialloc_try(dev: u32, inum: u32, kind: i16) -> *mut c_void;

    #[cfg(xv6_rust_ilock)]
    fn xv6_ilock_reload(inode: *mut c_void);

    #[cfg(xv6_rust_iget)]
    fn xv6_iget_inspect(index: u32, refs: *mut i32, dev: *mut u32, inum: *mut u32);

    #[cfg(xv6_rust_iput)]
    fn xv6_iput_references(inode: *mut c_void) -> i32;

    #[cfg(xv6_rust_iput)]
    fn xv6_iput_reclaim(inode: *mut c_void);
}

/// # Safety
/// The filesystem has an active transaction on dev, and ninodes is the
/// device's inode count from the superblock.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_ialloc(dev: u32, ninodes: u32, kind: i16) -> *mut c_void {
    struct Inode(*mut c_void);

    let inode = generated_ialloc::ialloc(ninodes, |inum| {
        require(
            inum > 0 && inum < ninodes,
            c"ialloc: try_inode requires a valid nonzero inode number",
        );
        // SAFETY: The caller holds the transaction and C locks the disk buffer.
        let address = unsafe { xv6_ialloc_try(dev, inum, kind) };
        (!address.is_null()).then_some(Inode(address))
    });
    match inode {
        Some(inode) => inode.0,
        None => unsafe { panic(c"ialloc: no inodes".as_ptr()) },
    }
}

/// # Safety
/// The caller holds the buffer lock. record is a writable 64-byte disk inode
/// record, and current_type is the type read from that record.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_initialize_inode(
    record: *mut [u8; 64],
    current_type: i16,
    kind: i16,
) -> i32 {
    if let Some(bytes) = generated_ialloc::initialize_inode(current_type, kind) {
        require(
            current_type == 0,
            c"ialloc: attempted to initialize an occupied inode",
        );
        // SAFETY: The caller has locked the complete writable record.
        unsafe { record.write(bytes) }
        1
    } else {
        0
    }
}

/// # Safety
/// The inode and buffer remain locked. addresses points to 13 live u32
/// addresses and record points to a separate writable 64-byte disk inode.
#[cfg(xv6_rust_iupdate)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_iupdate(
    record: *mut [u8; 64],
    kind: i16,
    major: i16,
    minor: i16,
    nlink: i16,
    size: u32,
    addresses: *const [u32; 13],
) {
    // SAFETY: The C inode lock protects the complete address array.
    let addresses = unsafe { &*addresses };
    let bytes = generated_iupdate::iupdate(kind, major, minor, nlink, size, addresses);
    // SAFETY: The C caller keeps the separate disk record locked and writable.
    unsafe { record.write(bytes) }
}

/// # Safety
/// inode is live and its sleep lock is held. valid reflects the inode's
/// cache state under that lock.
#[cfg(xv6_rust_ilock)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_ilock(inode: *mut c_void, valid: i32) {
    let reloaded = generated_ilock::ilock(valid != 0, || {
        require(valid == 0, c"ilock: do not reload a valid cached inode");
        // SAFETY: The C caller keeps the referenced inode locked during reload.
        unsafe { xv6_ilock_reload(inode) }
    });
    require(
        reloaded.is_some() == (valid == 0),
        c"ilock: reload an invalid cached inode exactly once",
    );
}

#[cfg(xv6_rust_ilock)]
#[repr(C)]
pub struct DecodedInode {
    kind: i16,
    major: i16,
    minor: i16,
    nlink: i16,
    size: u32,
    addresses: [u32; 13],
}

/// # Safety
/// The caller keeps the disk inode's 64 bytes locked and readable. decoded
/// is a separate writable C struct dinode with the layout pinned by xv6.
#[cfg(xv6_rust_ilock)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_decode_inode(
    record: *const [u8; 64],
    decoded: *mut DecodedInode,
) {
    // SAFETY: The C buffer remains locked and contains the complete record.
    let (kind, major, minor, nlink, size, addresses) =
        generated_ilock::decode_inode(unsafe { &*record });
    // SAFETY: C supplies a separate writable struct of the same layout.
    unsafe {
        decoded.write(DecodedInode {
            kind,
            major,
            minor,
            nlink,
            size,
            addresses,
        })
    }
}

/// # Safety
/// The inode cache spin lock is held, capacity is its slot count, and hit
/// points to writable storage in the C caller.
#[cfg(xv6_rust_iget)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_iget(dev: u32, inum: u32, capacity: u32, hit: *mut i32) -> i32 {
    let selected = generated_iget::iget(dev, inum, capacity, |index| {
        require(index < capacity, c"iget: inspect index outside inode cache");
        let (mut refs, mut slot_dev, mut slot_inum) = (0, 0, 0);
        // SAFETY: The C caller holds the cache lock and the index is in range.
        unsafe { xv6_iget_inspect(index, &mut refs, &mut slot_dev, &mut slot_inum) }
        (refs, slot_dev, slot_inum)
    });
    match selected {
        Some((index, is_hit)) => {
            require(
                index < capacity,
                c"iget: selected index outside inode cache",
            );
            // SAFETY: The output belongs to the active C caller.
            unsafe { hit.write(i32::from(is_hit)) }
            index as i32
        }
        None => -1,
    }
}

#[cfg(xv6_rust_idup)]
#[no_mangle]
pub extern "C" fn xv6_rust_idup(ref_count: i32) -> i32 {
    let next = generated_idup::idup(ref_count);
    require(
        ref_count.checked_add(1) == Some(next),
        c"idup: increment the live reference count by exactly one",
    );
    next
}

/// # Safety
/// The caller holds a live inode reference, the inode sleep lock, and the
/// filesystem transaction. The supplied values are read under the inode lock.
#[cfg(xv6_rust_iput)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_iput(inode: *mut c_void, valid: i32, nlink: i16) {
    use core::cell::Cell;

    let snapshot = Cell::new(None);
    generated_iput::iput(
        valid != 0,
        nlink,
        || {
            require(
                valid != 0 && nlink == 0,
                c"iput: inspect references only for a valid unlinked inode",
            );
            // SAFETY: The inode stays live and C takes the cache spin lock.
            let count = unsafe { xv6_iput_references(inode) };
            snapshot.set(Some(count));
            count
        },
        || {
            require(
                snapshot.get() == Some(1),
                c"iput: reclaim only after observing the last reference",
            );
            // SAFETY: The caller holds the inode lock and transaction, and the
            // unlinked inode has no reference beyond the caller's.
            unsafe { xv6_iput_reclaim(inode) }
        },
    );
}

#[cfg(xv6_rust_iput)]
#[no_mangle]
pub extern "C" fn xv6_rust_release_inode_ref(ref_count: i32) -> i32 {
    let next = generated_iput::release_inode_ref(ref_count);
    require(
        ref_count.checked_sub(1) == Some(next),
        c"iput: decrement the current reference count by exactly one",
    );
    next
}

#[no_mangle]
pub extern "C" fn xv6_rust_ialloc_test() {
    use generated_ialloc::{ialloc, initialize_inode};

    let mut next = 1;
    let selected = ialloc(8, |inum| {
        require(
            inum == next && inum <= 3,
            c"ialloc check: try inodes 1, 2, and 3, then stop",
        );
        next += 1;
        (inum == 3).then_some(70)
    });
    require(
        selected == Some(70) && next == 4,
        c"ialloc check: return the first available inode token",
    );

    let mut next = 1;
    let exhausted = ialloc(6, |inum| {
        require(
            inum == next,
            c"ialloc check: exhaustion test visited the wrong inode",
        );
        next += 1;
        None::<u32>
    });
    // The scan restarts at inode 1 on each call.
    require(
        exhausted.is_none() && next == 6,
        c"ialloc check: exhaustion visits every valid inode",
    );

    let none =
        |_| -> Option<u32> { unsafe { panic(c"ialloc check: inode zero is reserved".as_ptr()) } };
    require(
        ialloc(0, none).is_none() && ialloc(1, none).is_none(),
        c"ialloc check: no usable inodes",
    );
    let mut record = [0; 64];
    record[0] = 0x34;
    record[1] = 0x12;
    require(
        initialize_inode(0, 0x1234) == Some(record),
        c"ialloc check: zero the record and store the requested type in little-endian order",
    );
    require(
        initialize_inode(2, 1).is_none(),
        c"ialloc check: reject occupied disk inodes",
    );
}

#[cfg(xv6_rust_iupdate)]
#[no_mangle]
pub extern "C" fn xv6_rust_iupdate_test() {
    use generated_iupdate::iupdate;

    let addresses = core::array::from_fn(|index| 0x0102_0300 + index as u32);
    let bytes = iupdate(0x0102, -2, 0x0506, 0x0708, 0x1122_3344, &addresses);
    require(
        bytes[..12]
            == [
                0x02, 0x01, 0xfe, 0xff, 0x06, 0x05, 0x08, 0x07, 0x44, 0x33, 0x22, 0x11,
            ],
        c"iupdate check: encode type, major, minor, nlink, and size in order and little-endian",
    );
    for (index, address) in addresses.iter().enumerate() {
        let offset = 12 + 4 * index;
        require(
            bytes[offset..offset + 4] == address.to_le_bytes(),
            c"iupdate check: preserve every block address, including the indirect pointer",
        );
    }
}

#[cfg(xv6_rust_ilock)]
#[no_mangle]
pub extern "C" fn xv6_rust_ilock_test() {
    use generated_ilock::{decode_inode, ilock};

    let cached = ilock(true, || -> u32 {
        unsafe { panic(c"ilock check: reloaded a valid inode".as_ptr()) }
    });
    require(
        cached.is_none() && ilock(false, || 17) == Some(17),
        c"ilock check: reload only invalid cached inodes",
    );

    let mut record = [0; 64];
    record[..12].copy_from_slice(&[
        0x02, 0x01, 0xfe, 0xff, 0x06, 0x05, 0x08, 0x07, 0x44, 0x33, 0x22, 0x11,
    ]);
    for index in 0..13 {
        let offset = 12 + 4 * index;
        record[offset..offset + 4].copy_from_slice(&[index as u8, 3, 2, 1]);
    }
    let (kind, major, minor, nlink, size, addresses) = decode_inode(&record);
    require(
        (kind, major, minor, nlink, size) == (0x0102, -2, 0x0506, 0x0708, 0x1122_3344),
        c"ilock check: decode type, major, minor, nlink, and size in order and little-endian",
    );
    for (index, address) in addresses.into_iter().enumerate() {
        require(
            address == 0x0102_0300 + index as u32,
            c"ilock check: decode every direct and indirect address",
        );
    }
}

#[cfg(xv6_rust_iget)]
#[no_mangle]
pub extern "C" fn xv6_rust_iget_test() {
    use generated_iget::iget;

    let mut probed = 0;
    let hit = iget(2, 7, 5, |index| {
        let entries = [(0, 2, 7), (1, 3, 7), (2, 2, 8), (2, 2, 7)];
        require(
            index == probed && index < 4,
            c"iget check: scan in order and stop at the first live hit",
        );
        probed += 1;
        entries[index as usize]
    });
    require(
        hit == Some((3, true)) && probed == 4,
        c"iget check: prefer a live device-and-inode hit over an earlier empty slot",
    );

    let mut probed = 0;
    let empty = iget(2, 7, 4, |index| {
        let entries = [(-1, 2, 7), (0, 2, 7), (0, 0, 0), (1, 2, 8)];
        require(
            index == probed && index < 4,
            c"iget check: inspect the entire cache before recycling a slot",
        );
        probed += 1;
        entries[index as usize]
    });
    require(
        empty == Some((1, false)) && probed == 4,
        c"iget check: choose the first zero-reference slot on a miss",
    );
    require(
        iget(2, 7, 2, |_| (1, 2, 6)).is_none(),
        c"iget check: report a full cache on a miss",
    );
    let absent = iget(2, 7, 0, |_| unsafe {
        panic(c"iget check: inspected a zero-capacity cache".as_ptr())
    });
    require(
        absent.is_none(),
        c"iget check: zero capacity is an empty search",
    );
}

#[cfg(xv6_rust_idup)]
#[no_mangle]
pub extern "C" fn xv6_rust_idup_test() {
    use generated_idup::idup;

    require(
        idup(1) == 2 && idup(11) == 12 && idup(i32::MAX - 1) == i32::MAX,
        c"idup check: increment the reference count by exactly one",
    );
}

#[cfg(xv6_rust_iput)]
#[no_mangle]
pub extern "C" fn xv6_rust_iput_test() {
    use core::cell::Cell;
    use generated_iput::{iput, release_inode_ref};

    let no_refs = || -> i32 {
        unsafe {
            panic(c"iput check: skip the reference snapshot for invalid or linked inodes".as_ptr())
        }
    };
    let no_reclaim = || unsafe {
        panic(c"iput check: reclaimed an inode with links or another reference".as_ptr())
    };
    iput(false, 0, no_refs, no_reclaim);
    iput(true, 1, no_refs, no_reclaim);
    iput(true, -1, no_refs, no_reclaim);

    let mut inspected = false;
    iput(
        true,
        0,
        || {
            inspected = true;
            2
        },
        no_reclaim,
    );
    require(
        inspected,
        c"iput check: inspect the current references of a valid unlinked inode",
    );

    let trace = Cell::new(0);
    iput(
        true,
        0,
        || {
            trace.set(1);
            1
        },
        || {
            require(
                trace.get() == 1,
                c"iput check: read the reference count before reclaiming",
            );
            trace.set(2);
        },
    );
    require(
        trace.get() == 2,
        c"iput check: reclaim an unlinked inode on the last reference",
    );
    require(
        release_inode_ref(1) == 0 && release_inode_ref(3) == 2,
        c"iput check: decrement the separately supplied current count",
    );
}
