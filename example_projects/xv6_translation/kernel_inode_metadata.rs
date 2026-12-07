use core::ffi::c_void;

use super::{kernel_inode_io::require, panic};

#[path = "ialloc.rs"]
#[forbid(unsafe_code)]
mod generated_ialloc;

#[cfg(xv6_rust_iupdate)]
#[path = "iupdate.rs"]
#[forbid(unsafe_code)]
mod generated_iupdate;

extern "C" {
    fn xv6_ialloc_try(dev: u32, inum: u32, kind: i16) -> *mut c_void;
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
