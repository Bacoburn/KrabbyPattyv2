use core::cell::Cell;
use core::ffi::c_void;

use super::kernel_inode_io::require;

#[cfg(xv6_rust_acquire)]
#[path = "acquire.rs"]
#[forbid(unsafe_code)]
mod generated_acquire;
#[cfg(xv6_rust_consoleinit)]
#[path = "consoleinit.rs"]
#[forbid(unsafe_code)]
mod generated_consoleinit;
#[path = "initlock.rs"]
#[forbid(unsafe_code)]
mod generated_initlock;
#[cfg(xv6_rust_iunlock)]
#[path = "iunlock.rs"]
#[forbid(unsafe_code)]
mod generated_iunlock;
#[cfg(xv6_rust_iunlockput)]
#[path = "iunlockput.rs"]
#[forbid(unsafe_code)]
mod generated_iunlockput;
#[cfg(xv6_rust_mpchecksum)]
#[path = "mpchecksum.rs"]
#[forbid(unsafe_code)]
mod generated_mpchecksum;
#[cfg(xv6_rust_mpsearch1)]
#[path = "mpsearch1.rs"]
#[forbid(unsafe_code)]
mod generated_mpsearch1;
#[cfg(xv6_rust_namei)]
#[path = "namei.rs"]
#[forbid(unsafe_code)]
mod generated_namei;
#[cfg(xv6_rust_nameiparent)]
#[path = "nameiparent.rs"]
#[forbid(unsafe_code)]
mod generated_nameiparent;
#[cfg(xv6_rust_release)]
#[path = "release.rs"]
#[forbid(unsafe_code)]
mod generated_release;

/// C supplies the writable lock and its state initializer.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_initlock(
    lock: *mut c_void,
    name: *mut c_void,
    assign: unsafe extern "C" fn(*mut c_void, *mut c_void, u32, *mut c_void),
) {
    generated_initlock::initlock(name, |name, locked, owner| unsafe {
        assign(lock, name, locked, owner.unwrap_or(core::ptr::null_mut()));
    });
}

/// C owns the lock, interrupt state, atomic exchange, and hardware barrier.
#[cfg(xv6_rust_acquire)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_acquire(
    lock: *mut c_void,
    disable: unsafe extern "C" fn(),
    holding: unsafe extern "C" fn(*mut c_void) -> i32,
    exchange: unsafe extern "C" fn(*mut c_void) -> u32,
    barrier: unsafe extern "C" fn(),
) -> i32 {
    i32::from(generated_acquire::acquire(
        || unsafe { disable() },
        || unsafe { holding(lock) != 0 },
        || unsafe { exchange(lock) },
        || unsafe { barrier() },
    ))
}

/// C owns the lock, interrupt state, atomic store, and hardware barrier.
#[cfg(xv6_rust_release)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_release(
    lock: *mut c_void,
    holding: unsafe extern "C" fn(*mut c_void) -> i32,
    clear_owner: unsafe extern "C" fn(*mut c_void),
    barrier: unsafe extern "C" fn(),
    unlock: unsafe extern "C" fn(*mut c_void),
    restore: unsafe extern "C" fn(),
) -> i32 {
    i32::from(generated_release::release(
        || unsafe { holding(lock) != 0 },
        || unsafe { clear_owner(lock) },
        || unsafe { barrier() },
        || unsafe { unlock(lock) },
        || unsafe { restore() },
    ))
}

/// A non-null inode is valid for the supplied C callbacks.
#[cfg(xv6_rust_iunlock)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_iunlock(
    inode: *mut c_void,
    holding: unsafe extern "C" fn(*mut c_void) -> i32,
    references: unsafe extern "C" fn(*mut c_void) -> i32,
    unlock: unsafe extern "C" fn(*mut c_void),
) -> i32 {
    let inode = core::ptr::NonNull::new(inode).map(core::ptr::NonNull::as_ptr);
    i32::from(generated_iunlock::iunlock(
        inode,
        |inode| unsafe { holding(inode) != 0 },
        |inode| unsafe { references(inode) },
        |inode| unsafe { unlock(inode) },
    ))
}

/// C supplies an inode valid for its unlock and put operations.
#[cfg(xv6_rust_iunlockput)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_iunlockput(
    inode: *mut c_void,
    unlock: unsafe extern "C" fn(*mut c_void),
    put: unsafe extern "C" fn(*mut c_void),
) {
    generated_iunlockput::iunlockput(
        inode,
        |inode| unsafe { unlock(inode) },
        |inode| unsafe { put(inode) },
    );
}

#[cfg(xv6_rust_namei)]
type Lookup = unsafe extern "C" fn(*mut c_void, i32, *mut c_void) -> *mut c_void;

/// The path and scratch name buffer satisfy the C lookup's requirements.
#[cfg(xv6_rust_namei)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_namei(
    path: *mut c_void,
    name: *mut c_void,
    lookup: Lookup,
) -> *mut c_void {
    generated_namei::namei(path, name, |path, parent, name| unsafe {
        lookup(path, i32::from(parent), name)
    })
}

/// The path and caller's name buffer satisfy the C lookup's requirements.
#[cfg(xv6_rust_nameiparent)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_nameiparent(
    path: *mut c_void,
    name: *mut c_void,
    lookup: Lookup,
) -> *mut c_void {
    generated_nameiparent::nameiparent(path, name, |path, parent, name| unsafe {
        lookup(path, i32::from(parent), name)
    })
}

/// C supplies the console setup operations and IRQ routing callback.
#[cfg(xv6_rust_consoleinit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_consoleinit(
    init_lock: unsafe extern "C" fn(),
    register_device: unsafe extern "C" fn(),
    enable_locking: unsafe extern "C" fn(),
    enable_irq: unsafe extern "C" fn(i32, i32),
) {
    generated_consoleinit::consoleinit(
        || unsafe { init_lock() },
        || unsafe { register_device() },
        || unsafe { enable_locking() },
        |irq, cpu| unsafe { enable_irq(irq, cpu) },
    );
}

/// The nonempty region consists of `length` mapped firmware bytes.
#[cfg(xv6_rust_mpchecksum)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_mpchecksum(bytes: *const u8, length: u32) -> u8 {
    generated_mpchecksum::mpchecksum(unsafe { core::slice::from_raw_parts(bytes, length as usize) })
}

/// The nonempty region consists of `length` mapped firmware bytes.
#[cfg(xv6_rust_mpsearch1)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_mpsearch1(bytes: *const u8, length: u32) -> i32 {
    let region = unsafe { core::slice::from_raw_parts(bytes, length as usize) };
    match generated_mpsearch1::mpsearch1(region, generated_mpchecksum::mpchecksum) {
        Some(offset) => {
            require(
                offset % 16 == 0
                    && region
                        .len()
                        .checked_sub(offset)
                        .is_some_and(|size| size >= 16),
                c"mpsearch1: invalid record offset",
            );
            offset as i32
        }
        None => -1,
    }
}

#[no_mangle]
pub extern "C" fn xv6_rust_initlock_test() {
    let failure = c"initlock check: preserve the name, clear the lock and owner";
    for name in [None, Some(7)] {
        let called = Cell::new(false);
        generated_initlock::initlock(name, |actual, locked, owner| {
            require(
                !called.replace(true) && actual == name && locked == 0 && owner.is_none(),
                failure,
            );
        });
        require(called.get(), failure);
    }
}

#[cfg(xv6_rust_acquire)]
fn expect_order(expected: &[u8], failure: &core::ffi::CStr, run: impl FnOnce(&dyn Fn(u8))) {
    let next = Cell::new(0);
    run(&|event| {
        require(expected.get(next.get()) == Some(&event), failure);
        next.set(next.get() + 1);
    });
    require(next.get() == expected.len(), failure);
}

#[cfg(xv6_rust_acquire)]
#[no_mangle]
pub extern "C" fn xv6_rust_acquire_test() {
    let failure =
        c"acquire check: disable interrupts, check ownership, spin until zero, then fence";
    for (holding, spins, expected) in [
        (true, 0, &[1, 2][..]),
        (false, 0, &[1, 2, 3, 4][..]),
        (false, 2, &[1, 2, 3, 3, 3, 4][..]),
    ] {
        expect_order(expected, failure, |record| {
            let mut remaining = spins;
            let acquired = generated_acquire::acquire(
                || record(1),
                || {
                    record(2);
                    holding
                },
                || {
                    record(3);
                    if remaining == 0 {
                        0
                    } else {
                        remaining -= 1;
                        9
                    }
                },
                || record(4),
            );
            require(acquired != holding, failure);
        });
    }
}

#[cfg(xv6_rust_release)]
#[no_mangle]
pub extern "C" fn xv6_rust_release_test() {
    let failure =
        c"release check: verify owner, clear state, fence, unlock, then restore interrupts";
    for (holding, expected) in [(false, &[1][..]), (true, &[1, 2, 3, 4, 5][..])] {
        expect_order(expected, failure, |record| {
            let released = generated_release::release(
                || {
                    record(1);
                    holding
                },
                || record(2),
                || record(3),
                || record(4),
                || record(5),
            );
            require(released == holding, failure);
        });
    }
}

#[cfg(xv6_rust_iunlock)]
#[no_mangle]
pub extern "C" fn xv6_rust_iunlock_test() {
    let failure = c"iunlock check: reject null, unheld, or unreferenced inodes before unlocking";
    for (inode, holding, count, expected, unlocked) in [
        (None, true, 2, &[][..], false),
        (Some(23), false, 2, &[1][..], false),
        (Some(23), true, -1, &[1, 2][..], false),
        (Some(23), true, 0, &[1, 2][..], false),
        (Some(23), true, 1, &[1, 2, 3][..], true),
        (Some(23), true, 16, &[1, 2, 3][..], true),
    ] {
        expect_order(expected, failure, |record| {
            let result = generated_iunlock::iunlock(
                inode,
                |token| {
                    require(Some(token) == inode, failure);
                    record(1);
                    holding
                },
                |token| {
                    require(Some(token) == inode, failure);
                    record(2);
                    count
                },
                |token| {
                    require(Some(token) == inode, failure);
                    record(3);
                },
            );
            require(result == unlocked, failure);
        });
    }
}

#[cfg(xv6_rust_iunlockput)]
#[no_mangle]
pub extern "C" fn xv6_rust_iunlockput_test() {
    let failure = c"iunlockput check: unlock before dropping the same inode";
    expect_order(&[1, 2], failure, |record| {
        generated_iunlockput::iunlockput(
            37,
            |inode| {
                require(inode == 37, failure);
                record(1);
            },
            |inode| {
                require(inode == 37, failure);
                record(2);
            },
        );
    });
}

#[cfg(xv6_rust_namei)]
#[no_mangle]
pub extern "C" fn xv6_rust_namei_test() {
    let failure = c"namei check: use the original path and scratch buffer for a leaf lookup";
    for expected in [None, Some(9)] {
        let called = Cell::new(false);
        let result = generated_namei::namei(13, 21, |path, parent, name| {
            require(
                !called.replace(true) && path == 13 && !parent && name == 21,
                failure,
            );
            expected
        });
        require(called.get() && result == expected, failure);
    }
}

#[cfg(xv6_rust_nameiparent)]
#[no_mangle]
pub extern "C" fn xv6_rust_nameiparent_test() {
    let failure = c"nameiparent check: use the original path and caller buffer for a parent lookup";
    for expected in [None, Some(9)] {
        let called = Cell::new(false);
        let result = generated_nameiparent::nameiparent(13, 21, |path, parent, name| {
            require(
                !called.replace(true) && path == 13 && parent && name == 21,
                failure,
            );
            expected
        });
        require(called.get() && result == expected, failure);
    }
}

#[cfg(xv6_rust_consoleinit)]
#[no_mangle]
pub extern "C" fn xv6_rust_consoleinit_test() {
    let failure = c"consoleinit check: set up the console before enabling keyboard IRQ 1 on CPU 0";
    expect_order(&[1, 2, 3, 4], failure, |record| {
        generated_consoleinit::consoleinit(
            || record(1),
            || record(2),
            || record(3),
            |irq, cpu| {
                require((irq, cpu) == (1, 0), failure);
                record(4);
            },
        );
    });
}

#[cfg(xv6_rust_mpchecksum)]
#[no_mangle]
pub extern "C" fn xv6_rust_mpchecksum_test() {
    let failure = c"mpchecksum check: sum unsigned bytes modulo 256";
    for (bytes, expected) in [
        (&[][..], 0),
        (&[0xff][..], 255),
        (&[0xf0, 0x20, 0x80, 0xff][..], 143),
    ] {
        require(generated_mpchecksum::mpchecksum(bytes) == expected, failure);
    }
}

#[cfg(xv6_rust_mpsearch1)]
#[no_mangle]
pub extern "C" fn xv6_rust_mpsearch1_test() {
    let failure =
        c"mpsearch1 check: check aligned signatures and return the first valid full record";
    let mut region = [0u8; 65];
    for offset in [16, 32, 48] {
        region[offset..offset + 4].copy_from_slice(b"_MP_");
        region[offset + 15] = if offset == 16 { 0 } else { 165 };
    }
    region[1..5].copy_from_slice(b"_MP_");
    let calls = Cell::new(0);
    let checksum = |record: &[u8]| {
        require(record.len() == 16 && record.starts_with(b"_MP_"), failure);
        calls.set(calls.get() + 1);
        generated_mpchecksum::mpchecksum(record)
    };
    require(
        generated_mpsearch1::mpsearch1(&region, checksum) == Some(32),
        failure,
    );
    require(calls.get() == 2, failure);
    calls.set(0);
    require(
        generated_mpsearch1::mpsearch1(&region[..47], checksum).is_none(),
        failure,
    );
    require(calls.get() == 1, failure);
}
