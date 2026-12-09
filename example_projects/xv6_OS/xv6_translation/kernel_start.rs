use core::cell::Cell;
#[cfg(xv6_rust_fileinit)]
use core::ffi::c_char;
#[cfg(xv6_rust_mpconfig)]
use core::ffi::c_void;

use super::kernel_inode_io::require;

#[cfg(xv6_rust_fileinit)]
#[path = "fileinit.rs"]
#[forbid(unsafe_code)]
mod generated_fileinit;
#[cfg(xv6_rust_getcallerpcs)]
#[path = "getcallerpcs.rs"]
#[forbid(unsafe_code)]
mod generated_getcallerpcs;
#[cfg(xv6_rust_mpconfig)]
#[path = "mpconfig.rs"]
#[forbid(unsafe_code)]
mod generated_mpconfig;
#[cfg(xv6_rust_mpenter)]
#[path = "mpenter.rs"]
#[forbid(unsafe_code)]
mod generated_mpenter;
#[cfg(xv6_rust_mpinit)]
#[path = "mpinit.rs"]
#[forbid(unsafe_code)]
mod generated_mpinit;
#[cfg(xv6_rust_mpmain)]
#[path = "mpmain.rs"]
#[forbid(unsafe_code)]
mod generated_mpmain;
#[path = "mpsearch.rs"]
#[forbid(unsafe_code)]
mod generated_mpsearch;
#[cfg(xv6_rust_pinit)]
#[path = "pinit.rs"]
#[forbid(unsafe_code)]
mod generated_pinit;
#[cfg(xv6_rust_startothers)]
#[path = "startothers.rs"]
#[forbid(unsafe_code)]
mod generated_startothers;
#[cfg(xv6_rust_kernel_main)]
#[forbid(unsafe_code)]
mod generated_kernel_main {
    use super::BootStep;
    include!("kernel_main.rs");
}

/// C supplies a probe for the mapped legacy MP search regions.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_mpsearch(
    ebda_segment: u16,
    base_kib: u16,
    probe: unsafe extern "C" fn(u32, i32) -> *mut core::ffi::c_void,
) -> *mut core::ffi::c_void {
    generated_mpsearch::mpsearch(ebda_segment, base_kib, |address, length| {
        core::ptr::NonNull::new(unsafe { probe(address, length) })
    })
    .map_or(core::ptr::null_mut(), core::ptr::NonNull::as_ptr)
}

/// C supplies a mapped firmware header and its checksum operation.
#[cfg(xv6_rust_mpconfig)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_mpconfig(
    address: u32,
    header: unsafe extern "C" fn(u32, *mut i32, *mut u8) -> *mut c_void,
    checksum: unsafe extern "C" fn(*mut c_void) -> u8,
) -> *mut c_void {
    generated_mpconfig::mpconfig(
        address,
        |address| {
            let mut signature = 0;
            let mut version = 0;
            let table = unsafe { header(address, &mut signature, &mut version) };
            (table, signature != 0, version)
        },
        |table| unsafe { checksum(table) },
    )
    .unwrap_or(core::ptr::null_mut())
}

/// C owns the readable table region, controller state, and output callbacks.
#[cfg(xv6_rust_mpinit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_mpinit(
    entries: *const u8,
    length: u32,
    capacity: u32,
    imcr_present: i32,
    record_cpu: unsafe extern "C" fn(u8),
    record_ioapic: unsafe extern "C" fn(u8),
    mask_external: unsafe extern "C" fn(),
) -> i32 {
    let entries = unsafe { core::slice::from_raw_parts(entries, length as usize) };
    let mut remaining = capacity;
    i32::from(generated_mpinit::mpinit(
        entries,
        capacity as usize,
        imcr_present != 0,
        |apicid| {
            require(remaining > 0, c"mpinit: too many processors");
            remaining -= 1;
            unsafe { record_cpu(apicid) };
        },
        |apicid| unsafe { record_ioapic(apicid) },
        || unsafe { mask_external() },
    ))
}

/// C supplies a valid stack-frame reader and ten writable PC slots.
#[cfg(xv6_rust_getcallerpcs)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_getcallerpcs(
    frame: u32,
    kernel_base: u32,
    pcs: *mut [u32; 10],
    read: unsafe extern "C" fn(u32, *mut u32, *mut u32),
) {
    let result = generated_getcallerpcs::getcallerpcs(frame, kernel_base, |address| {
        require(
            address != 0 && address >= kernel_base && address != u32::MAX,
            c"getcallerpcs: invalid frame",
        );
        let mut previous = 0;
        let mut pc = 0;
        unsafe { read(address, &mut previous, &mut pc) };
        (previous, pc)
    });
    unsafe { *pcs = result };
}

#[cfg(xv6_rust_fileinit)]
type InitLock = unsafe extern "C" fn(*mut c_void, *const c_char);

/// C supplies a writable file-table spinlock and its initializer.
#[cfg(xv6_rust_fileinit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_fileinit(lock: *mut c_void, init: InitLock) {
    generated_fileinit::fileinit(lock, |lock, name| unsafe { init(lock, name.as_ptr()) });
}

/// C supplies a writable process-table spinlock and its initializer.
#[cfg(xv6_rust_pinit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_pinit(lock: *mut c_void, init: InitLock) {
    generated_pinit::pinit(lock, |lock, name| unsafe { init(lock, name.as_ptr()) });
}

/// C supplies the boot trampoline and the startup operations for each AP.
#[cfg(xv6_rust_startothers)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_startothers(
    count: u32,
    boot_cpu: u32,
    entry: u32,
    copy_entry: unsafe extern "C" fn(),
    prepare: unsafe extern "C" fn(u32) -> u8,
    start: unsafe extern "C" fn(u8, u32),
    wait: unsafe extern "C" fn(u32),
) {
    generated_startothers::startothers(
        count as usize,
        boot_cpu as usize,
        entry,
        || unsafe { copy_entry() },
        |index| unsafe { prepare(index as u32) },
        |apicid, address| unsafe { start(apicid, address) },
        |index| unsafe { wait(index as u32) },
    );
}

/// C supplies the early application-processor setup operations.
#[cfg(xv6_rust_mpenter)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_mpenter(
    switch_page_table: unsafe extern "C" fn(),
    init_segments: unsafe extern "C" fn(),
    init_lapic: unsafe extern "C" fn(),
) {
    generated_mpenter::mpenter(
        || unsafe { switch_page_table() },
        || unsafe { init_segments() },
        || unsafe { init_lapic() },
    );
}

/// C supplies the setup operations common to all CPUs.
#[cfg(xv6_rust_mpmain)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_mpmain(
    announce: unsafe extern "C" fn(),
    load_idt: unsafe extern "C" fn(),
    mark_started: unsafe extern "C" fn(),
) {
    generated_mpmain::mpmain(
        || unsafe { announce() },
        || unsafe { load_idt() },
        || unsafe { mark_started() },
    );
}

// The discriminants index bootstrap_steps in main.c.
#[cfg(xv6_rust_kernel_main)]
#[repr(usize)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BootStep {
    EarlyAllocator,
    KernelPageTable,
    DiscoverProcessors,
    LocalApic,
    Segments,
    LegacyPic,
    IoApic,
    Console,
    Serial,
    ProcessTable,
    TrapVectors,
    BufferCache,
    FileTable,
    Disk,
    ApplicationProcessors,
    RemainingAllocator,
    FirstProcess,
}

/// C supplies the immutable bootstrap callback table in discriminant order.
#[cfg(xv6_rust_kernel_main)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_kernel_main(steps: *const [unsafe extern "C" fn(); 17]) {
    let steps = unsafe { &*steps };
    generated_kernel_main::kernel_main(|step| unsafe { steps[step as usize]() });
}

fn check_order<T: PartialEq>(
    expected: &[T],
    failure: &core::ffi::CStr,
    run: impl FnOnce(&dyn Fn(T)),
) {
    let index = Cell::new(0);
    run(&|event| {
        require(expected.get(index.get()) == Some(&event), failure);
        index.set(index.get() + 1);
    });
    require(index.get() == expected.len(), failure);
}

#[no_mangle]
pub extern "C" fn xv6_rust_mpsearch_test() {
    let failure = c"mpsearch check: prefer the EBDA or base-memory tail before probing ROM";
    let rom = (0xf0000, 0x10000);
    for (ebda, base, hit, expected) in [
        (0x9fc0, 640, Some(0x9fc00), &[(0x9fc00, 1024)][..]),
        (0x8800, 640, Some(0xf0000), &[(0x88000, 1024), rom][..]),
        (0, 632, Some(631 * 1024), &[(631 * 1024, 1024)][..]),
        (0, 640, None, &[(639 * 1024, 1024), rom][..]),
        (0, 0, Some(0xf0000), &[rom][..]),
    ] {
        check_order(expected, failure, |record| {
            let result = generated_mpsearch::mpsearch(ebda, base, |address, length| {
                record((address, length));
                hit.filter(|hit| *hit == address)
            });
            require(result == hit, failure);
        });
    }
}

#[cfg(xv6_rust_mpconfig)]
#[no_mangle]
pub extern "C" fn xv6_rust_mpconfig_test() {
    let failure =
        c"mpconfig check: require address, PCMP signature, supported version, and zero checksum";
    for (address, signature, version, sum, trace, accepted) in [
        (0, true, 1, 0, &[][..], false),
        (0xf0010, false, 4, 0, &[1][..], false),
        (0xf0010, true, 3, 0, &[1][..], false),
        (0xf0010, true, 4, 1, &[1, 2][..], false),
        (0xf0010, true, 1, 0, &[1, 2][..], true),
        (0xf0010, true, 4, 0, &[1, 2][..], true),
    ] {
        check_order(trace, failure, |record| {
            let result = generated_mpconfig::mpconfig(
                address,
                |actual| {
                    require(actual == address, failure);
                    record(1);
                    (23, signature, version)
                },
                |token| {
                    require(token == 23, failure);
                    record(2);
                    sum
                },
            );
            require(result == accepted.then_some(23), failure);
        });
    }
}

#[cfg(xv6_rust_mpinit)]
#[no_mangle]
pub extern "C" fn xv6_rust_mpinit_test() {
    let failure =
        c"mpinit check: consume complete records in order, cap CPUs, and mask only on success";
    let mut entries = [0u8; 72];
    entries[1] = 12;
    entries[20] = 1;
    entries[28] = 2;
    entries[29] = 5;
    entries[37] = 31;
    entries[56] = 3;
    entries[64] = 4;
    for (data, capacity, imcr, expected, accepted) in [
        (&entries[..], 2, true, &[12, 0x105, 31, 0x200][..], true),
        (&entries[..], 1, true, &[12, 0x105, 0x200][..], true),
        (&entries[..], 0, false, &[0x105][..], true),
        (&entries[..35], 2, true, &[12][..], false),
        (&[7][..], 2, true, &[][..], false),
        (&[][..], 2, true, &[0x200][..], true),
    ] {
        check_order(expected, failure, |record| {
            let result = generated_mpinit::mpinit(
                data,
                capacity,
                imcr,
                |apicid| record(u16::from(apicid)),
                |apicid| record(0x100 + u16::from(apicid)),
                || record(0x200),
            );
            require(result == accepted, failure);
        });
    }
}

#[cfg(xv6_rust_getcallerpcs)]
#[no_mangle]
pub extern "C" fn xv6_rust_getcallerpcs_test() {
    let failure = c"getcallerpcs check: stop at invalid frames and zero-fill up to ten PCs";
    let base = 0x8000_0000;
    for end in [0, base - 1, u32::MAX] {
        check_order(&[base, base + 8], failure, |record| {
            let result = generated_getcallerpcs::getcallerpcs(base, base, |frame| {
                record(frame);
                if frame == base {
                    (base + 8, 5)
                } else {
                    (end, 3)
                }
            });
            require(result == [5, 3, 0, 0, 0, 0, 0, 0, 0, 0], failure);
        });
        check_order(&[], failure, |record| {
            let result = generated_getcallerpcs::getcallerpcs(end, base, |frame| {
                record(frame);
                (0, 9)
            });
            require(result == [0; 10], failure);
        });
    }
    let calls = Cell::new(0);
    let result = generated_getcallerpcs::getcallerpcs(base, base, |frame| {
        require(frame == base + 8 * calls.get(), failure);
        calls.set(calls.get() + 1);
        (frame + 8, calls.get())
    });
    require(
        calls.get() == 10 && result == [1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        failure,
    );
}

#[cfg(xv6_rust_fileinit)]
#[no_mangle]
pub extern "C" fn xv6_rust_fileinit_test() {
    let failure = c"fileinit check: initialize the supplied lock with the ftable name";
    check_order(&[(5, c"ftable")], failure, |record| {
        generated_fileinit::fileinit(5, |lock, name| record((lock, name)));
    });
}

#[cfg(xv6_rust_pinit)]
#[no_mangle]
pub extern "C" fn xv6_rust_pinit_test() {
    let failure = c"pinit check: initialize the supplied lock with the ptable name";
    check_order(&[(9, c"ptable")], failure, |record| {
        generated_pinit::pinit(9, |lock, name| record((lock, name)));
    });
}

#[cfg(xv6_rust_startothers)]
#[no_mangle]
pub extern "C" fn xv6_rust_startothers_test() {
    let failure =
        c"startothers check: launch each non-boot CPU and wait before reusing the trampoline";
    let entry = 0x7000;
    for (count, boot_cpu, trace) in [
        (0, 0, &[0][..]),
        (1, 0, &[0][..]),
        (3, 1, &[0, 10, 20, 30, 12, 22, 32][..]),
    ] {
        check_order(trace, failure, |record| {
            generated_startothers::startothers(
                count,
                boot_cpu,
                entry,
                || record(0),
                |index| {
                    require(index < count && index != boot_cpu, failure);
                    record(10 + index);
                    8 + index as u8
                },
                |apicid, address| {
                    require(apicid >= 8 && address == entry, failure);
                    record(20 + usize::from(apicid - 8));
                },
                |index| record(30 + index),
            );
        });
    }
}

#[cfg(xv6_rust_mpenter)]
#[no_mangle]
pub extern "C" fn xv6_rust_mpenter_test() {
    let failure = c"mpenter check: switch the page table before loading segments and the LAPIC";
    check_order(&[1, 2, 3], failure, |record| {
        generated_mpenter::mpenter(|| record(1), || record(2), || record(3));
    });
}

#[cfg(xv6_rust_mpmain)]
#[no_mangle]
pub extern "C" fn xv6_rust_mpmain_test() {
    let failure = c"mpmain check: load the IDT before publishing CPU readiness";
    check_order(&[1, 2, 3], failure, |record| {
        generated_mpmain::mpmain(|| record(1), || record(2), || record(3));
    });
}

#[cfg(xv6_rust_kernel_main)]
#[no_mangle]
pub extern "C" fn xv6_rust_kernel_main_test() {
    use BootStep::*;
    let failure =
        c"kernel_main check: preserve the complete bootstrap order through first process setup";
    check_order(
        &[
            EarlyAllocator,
            KernelPageTable,
            DiscoverProcessors,
            LocalApic,
            Segments,
            LegacyPic,
            IoApic,
            Console,
            Serial,
            ProcessTable,
            TrapVectors,
            BufferCache,
            FileTable,
            Disk,
            ApplicationProcessors,
            RemainingAllocator,
            FirstProcess,
        ],
        failure,
        |record| {
            generated_kernel_main::kernel_main(record);
        },
    );
}
