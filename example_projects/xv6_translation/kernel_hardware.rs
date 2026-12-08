use core::cell::Cell;

use super::kernel_inode_io::require;

#[path = "lapicid.rs"]
#[forbid(unsafe_code)]
mod generated_lapicid;

#[cfg(xv6_rust_lapiceoi)]
#[path = "lapiceoi.rs"]
#[forbid(unsafe_code)]
mod generated_lapiceoi;

#[cfg(xv6_rust_lapicinit)]
#[path = "lapicinit.rs"]
#[forbid(unsafe_code)]
mod generated_lapicinit;

#[cfg(xv6_rust_lapicstartap)]
#[path = "lapicstartap.rs"]
#[forbid(unsafe_code)]
mod generated_lapicstartap;

#[cfg(xv6_rust_ioapicinit)]
#[path = "ioapicinit.rs"]
#[forbid(unsafe_code)]
mod generated_ioapicinit;

#[cfg(xv6_rust_ioapicenable)]
#[path = "ioapicenable.rs"]
#[forbid(unsafe_code)]
mod generated_ioapicenable;

#[cfg(xv6_rust_picinit)]
#[path = "picinit.rs"]
#[forbid(unsafe_code)]
mod generated_picinit;

#[cfg(xv6_rust_idewait)]
#[path = "idewait.rs"]
#[forbid(unsafe_code)]
mod generated_idewait;

#[cfg(xv6_rust_ideinit)]
#[path = "ideinit.rs"]
#[forbid(unsafe_code)]
mod generated_ideinit;

#[cfg(xv6_rust_idestart)]
#[path = "idestart.rs"]
#[forbid(unsafe_code)]
mod generated_idestart;

#[cfg(xv6_rust_lapicinit)]
type WriteRegister = unsafe extern "C" fn(u32, u32);

/// # Safety
/// read_id reads the local APIC ID by MMIO only when present is nonzero.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_lapicid(
    present: i32,
    read_id: unsafe extern "C" fn() -> u32,
) -> i32 {
    generated_lapicid::lapicid(present != 0, || {
        require(
            present != 0,
            c"lapicid: read only when the local APIC is present",
        );
        unsafe { read_id() }
    })
}

/// # Safety
/// acknowledge writes EOI to the local APIC only when it is present.
#[cfg(xv6_rust_lapiceoi)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_lapiceoi(present: i32, acknowledge: unsafe extern "C" fn()) {
    generated_lapiceoi::lapiceoi(present != 0, || {
        require(
            present != 0,
            c"lapiceoi: acknowledge only with a local APIC",
        );
        unsafe { acknowledge() };
    });
}

/// # Safety
/// C reads and writes the present local APIC and flushes writes.
#[cfg(xv6_rust_lapicinit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_lapicinit(
    present: i32,
    read: unsafe extern "C" fn(u32) -> u32,
    write: WriteRegister,
) {
    generated_lapicinit::lapicinit(
        present != 0,
        |index| {
            require(
                present != 0 && matches!(index, 12 | 192),
                c"lapicinit: invalid read",
            );
            unsafe { read(index) }
        },
        |index, value| {
            require(
                present != 0
                    && matches!(
                        index,
                        32 | 44 | 60 | 160 | 192 | 196 | 200 | 208 | 212 | 216 | 220 | 224 | 248
                    ),
                c"lapicinit: invalid write",
            );
            unsafe { write(index, value) };
        },
    );
}

/// # Safety
/// C has configured the warm reset vector for address on the target AP.
#[cfg(xv6_rust_lapicstartap)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_lapicstartap(
    apic_id: u8,
    address: u32,
    write: WriteRegister,
    delay: unsafe extern "C" fn(i32),
) {
    generated_lapicstartap::lapicstartap(
        apic_id,
        address,
        |index, value| {
            require(
                matches!(index, 192 | 196),
                c"lapicstartap: only write ICR registers",
            );
            unsafe { write(index, value) };
        },
        |microseconds| unsafe { delay(microseconds) },
    );
}

/// # Safety
/// C's write callback programs the I/O APIC redirection registers.
#[cfg(xv6_rust_ioapicinit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_ioapicinit(version: u32, write: WriteRegister) {
    let entries = ((version >> 16) & 0xff) + 1;
    generated_ioapicinit::ioapicinit(version, |index, value| {
        require(
            (0x10..0x10 + 2 * entries).contains(&index),
            c"ioapicinit: invalid redirection register",
        );
        unsafe { write(index, value) };
    });
}

/// # Safety
/// C supplies a valid IRQ, destination APIC ID, and register write callback.
#[cfg(xv6_rust_ioapicenable)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_ioapicenable(irq: u32, cpu: u32, write: WriteRegister) {
    let first = 0x10 + 2 * irq;
    generated_ioapicenable::ioapicenable(irq, cpu, |index, value| {
        require(
            (first..=first + 1).contains(&index),
            c"ioapicenable: invalid redirection register",
        );
        unsafe { write(index, value) };
    });
}

/// # Safety
/// C's write callback performs I/O on the two legacy interrupt mask ports.
#[cfg(xv6_rust_picinit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_picinit(write: unsafe extern "C" fn(u16, u8)) {
    generated_picinit::picinit(|port, value| {
        require(
            matches!(port, 0x21 | 0xa1),
            c"picinit: invalid PIC mask port",
        );
        unsafe { write(port, value) };
    });
}

/// # Safety
/// C reads the selected IDE controller's volatile status register.
#[cfg(xv6_rust_idewait)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_idewait(
    check_error: i32,
    read: unsafe extern "C" fn() -> u8,
) -> i32 {
    generated_idewait::idewait(check_error != 0, || unsafe { read() })
}

/// # Safety
/// C initializes the controller and supplies the drive select and status I/O.
#[cfg(xv6_rust_ideinit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_ideinit(
    select: unsafe extern "C" fn(u8),
    status: unsafe extern "C" fn() -> u8,
) -> i32 {
    i32::from(generated_ideinit::ideinit(
        |disk| {
            require(
                matches!(disk, 0xe0 | 0xf0),
                c"ideinit: invalid disk selection",
            );
            unsafe { select(disk) };
        },
        || unsafe { status() },
    ))
}

/// # Safety
/// C passes writable space for six register bytes, used only on success.
#[cfg(xv6_rust_idestart)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_idestart(
    block: u32,
    blocks: u32,
    sectors: u32,
    device: u32,
    dirty: i32,
    output: *mut [u8; 6],
) -> i32 {
    match generated_idestart::idestart(block, blocks, sectors, device, dirty != 0) {
        Ok(taskfile) => {
            unsafe { *output = taskfile };
            0
        }
        Err(code) => {
            require(matches!(code, 1 | 2), c"idestart: invalid error code");
            code
        }
    }
}

#[no_mangle]
pub extern "C" fn xv6_rust_lapicid_test() {
    let failure = c"lapicid check: read only when present and return the unsigned high byte";
    for (present, raw, expected) in [
        (false, u32::MAX, 0),
        (true, 0x00ff_ffff, 0),
        (true, 0xfd_12_34_56, 253),
    ] {
        let read = Cell::new(false);
        let result = generated_lapicid::lapicid(present, || {
            require(present, failure);
            read.set(true);
            raw
        });
        require(result == expected && read.get() == present, failure);
    }
}

#[cfg(xv6_rust_lapiceoi)]
#[no_mangle]
pub extern "C" fn xv6_rust_lapiceoi_test() {
    for present in [false, true] {
        let mut acknowledged = false;
        generated_lapiceoi::lapiceoi(present, || acknowledged = true);
        require(
            acknowledged == present,
            c"lapiceoi check: acknowledge exactly when present",
        );
    }
}

#[cfg(xv6_rust_lapicinit)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum ApicOperation {
    Read(u32),
    Write(u32, u32),
    #[cfg(xv6_rust_lapicstartap)]
    Delay(i32),
}

#[cfg(xv6_rust_lapicinit)]
#[no_mangle]
pub extern "C" fn xv6_rust_lapicinit_test() {
    use core::cell::RefCell;
    use ApicOperation::{Read, Write};

    extern "C" {
        fn cprintf(format: *const core::ffi::c_char, ...);
    }

    let failure = c"lapicinit check: wrong register operation or order";
    let operations = [
        Write(60, 0x13f),
        Write(248, 0x0b),
        Write(200, 0x20020),
        Write(224, 10_000_000),
        Write(212, 0x10000),
        Write(216, 0x10000),
        Read(12),
        Write(208, 0x10000),
        Write(220, 51),
        Write(160, 0),
        Write(160, 0),
        Write(44, 0),
        Write(196, 0),
        Write(192, 0x88500),
        Read(192),
        Read(192),
        Write(32, 0),
    ];
    for (present, version, performance_counter) in [
        (false, 0x0304_ab12, true),
        (true, 0xff03_ff14, false),
        (true, 0x0004_ab12, true),
    ] {
        let expected = RefCell::new(operations.into_iter().filter(|operation| {
            present && (performance_counter || *operation != Write(208, 0x10000))
        }));
        let step = Cell::new(1);
        let expect = |actual| {
            let next = expected.borrow_mut().next();
            if next != actual {
                let print = |label: &core::ffi::CStr, op| {
                    // SAFETY: The format and label are NUL-terminated. %d and %x take 32-bit arguments.
                    unsafe {
                        match op {
                            Some(Read(index)) => {
                                cprintf(c"%s read(%d)\n".as_ptr(), label.as_ptr(), index)
                            }
                            Some(Write(index, value)) => cprintf(
                                c"%s write(%d, 0x%x)\n".as_ptr(),
                                label.as_ptr(),
                                index,
                                value,
                            ),
                            #[cfg(xv6_rust_lapicstartap)]
                            Some(ApicOperation::Delay(us)) => {
                                cprintf(c"%s delay(%d)\n".as_ptr(), label.as_ptr(), us)
                            }
                            None => cprintf(c"%s return\n".as_ptr(), label.as_ptr()),
                        }
                    }
                };
                // SAFETY: The format is NUL-terminated and all arguments are 32 bits.
                unsafe {
                    cprintf(
                        c"lapicinit present=%d version=0x%x operation %d\n".as_ptr(),
                        i32::from(present),
                        version,
                        step.get(),
                    );
                }
                print(c"expected", next);
                print(c"got", actual);
                require(false, failure);
            }
            step.set(step.get() + 1);
        };
        let busy = Cell::new(true);
        generated_lapicinit::lapicinit(
            present,
            |index| {
                expect(Some(Read(index)));
                if index == 12 {
                    version
                } else if busy.replace(false) {
                    0x1001
                } else {
                    1
                }
            },
            |index, value| expect(Some(Write(index, value))),
        );
        expect(None);
    }
}

#[cfg(xv6_rust_lapicstartap)]
#[no_mangle]
pub extern "C" fn xv6_rust_lapicstartap_test() {
    use ApicOperation::{Delay, Write};

    let failure = c"lapicstartap check: send INIT assert and release followed by two startup IPIs";
    for (apic_id, address, target, startup) in [
        (2, 0x7000, 0x0200_0000, 0x607),
        (0xab, 0xfa23, 0xab00_0000, 0x60f),
    ] {
        let expected = [
            Write(196, target),
            Write(192, 0xc500),
            Delay(200),
            Write(192, 0x8500),
            Delay(100),
            Write(196, target),
            Write(192, startup),
            Delay(200),
            Write(196, target),
            Write(192, startup),
            Delay(200),
        ];
        let next = Cell::new(0);
        let event = |actual| {
            let index = next.get();
            require(expected.get(index) == Some(&actual), failure);
            next.set(index + 1);
        };
        generated_lapicstartap::lapicstartap(
            apic_id,
            address,
            |i, v| event(Write(i, v)),
            |us| event(Delay(us)),
        );
        require(next.get() == expected.len(), failure);
    }
}

#[cfg(xv6_rust_ioapicinit)]
#[no_mangle]
pub extern "C" fn xv6_rust_ioapicinit_test() {
    let failure =
        c"ioapicinit check: mask and clear each redirection pair through the inclusive maximum";
    for (version, entries) in [(0xff00_ab12, 1), (0x0002_0011, 3), (0xffff_0000, 256)] {
        let mut next = 0;
        generated_ioapicinit::ioapicinit(version, |index, value| {
            require(next < 2 * entries && index == 0x10 + next, failure);
            let expected = if next % 2 == 0 {
                0x10000 | (32 + next / 2)
            } else {
                0
            };
            require(value == expected, failure);
            next += 1;
        });
        require(next == 2 * entries, failure);
    }
}

#[cfg(xv6_rust_ioapicenable)]
#[no_mangle]
pub extern "C" fn xv6_rust_ioapicenable_test() {
    extern "C" {
        fn cprintf(format: *const core::ffi::c_char, ...);
    }

    let failure = c"ioapicenable check: wrong redirection write or order";
    for (irq, cpu, expected) in [
        (0, 0, [(16, 32), (17, 0)]),
        (14, 3, [(44, 46), (45, 0x0300_0000)]),
        (23, 255, [(62, 55), (63, 0xff00_0000)]),
    ] {
        let mut next = 0;
        let mut expect = |actual| {
            let wanted = expected.get(next).copied();
            if wanted != actual {
                let print = |label: &core::ffi::CStr, write: Option<(u32, u32)>| {
                    // SAFETY: The format and label are NUL-terminated. %x takes a 32-bit word.
                    unsafe {
                        if let Some((register, value)) = write {
                            cprintf(
                                c"%s write(0x%x, 0x%x)\n".as_ptr(),
                                label.as_ptr(),
                                register,
                                value,
                            );
                        } else {
                            cprintf(c"%s return\n".as_ptr(), label.as_ptr());
                        }
                    }
                };
                // SAFETY: The format is NUL-terminated and all arguments are 32 bits.
                unsafe {
                    cprintf(
                        c"ioapicenable IRQ %d CPU %d, operation %d\n".as_ptr(),
                        irq,
                        cpu,
                        next as i32 + 1,
                    );
                }
                print(c"expected", wanted);
                print(c"got", actual);
                require(false, failure);
            }
            next += 1;
        };
        generated_ioapicenable::ioapicenable(irq, cpu, |index, value| {
            expect(Some((index, value)));
        });
        expect(None);
    }
}

#[cfg(xv6_rust_picinit)]
#[no_mangle]
pub extern "C" fn xv6_rust_picinit_test() {
    let failure = c"picinit check: mask the master PIC then the slave PIC";
    let expected = [(0x21, 0xff), (0xa1, 0xff)];
    let mut next = 0;
    generated_picinit::picinit(|port, byte| {
        require(expected.get(next) == Some(&(port, byte)), failure);
        next += 1;
    });
    require(next == expected.len(), failure);
}

#[cfg(xv6_rust_idewait)]
#[no_mangle]
pub extern "C" fn xv6_rust_idewait_test() {
    let failure =
        c"idewait check: poll through busy or unready status, then check the final error bits";
    for (check_error, samples, expected) in [
        (true, &[0x40][..], 0),
        (true, &[0xc1, 0x20, 0x80, 0x40][..], 0),
        (true, &[0xc0, 0x41][..], -1),
        (true, &[0x20, 0x60][..], -1),
        (false, &[0x00, 0x61][..], 0),
        (true, &[0x44][..], 0),
    ] {
        let mut next = 0;
        let result = generated_idewait::idewait(check_error, || {
            require(next < samples.len(), failure);
            let status = samples[next];
            next += 1;
            status
        });
        require(result == expected && next == samples.len(), failure);
    }
}

#[cfg(xv6_rust_ideinit)]
#[no_mangle]
pub extern "C" fn xv6_rust_ideinit_test() {
    let failure = c"ideinit check: probe disk one at most 1000 times and always reselect disk zero";
    for (ready_at, expected_polls, expected) in [
        (1, 1, true),
        (3, 3, true),
        (1000, 1000, true),
        (1001, 1000, false),
    ] {
        let phase = Cell::new(0);
        let polls = Cell::new(0);
        let actual = generated_ideinit::ideinit(
            |disk| match phase.replace(phase.get() + 1) {
                0 => require(disk == 0xf0 && polls.get() == 0, failure),
                1 => require(disk == 0xe0 && polls.get() == expected_polls, failure),
                _ => require(false, failure),
            },
            || {
                require(phase.get() == 1 && polls.get() < expected_polls, failure);
                let count = polls.get() + 1;
                polls.set(count);
                if count == ready_at {
                    0x01
                } else {
                    0
                }
            },
        );
        require(
            actual == expected && phase.get() == 2 && polls.get() == expected_polls,
            failure,
        );
    }
}

#[cfg(xv6_rust_idestart)]
#[no_mangle]
pub extern "C" fn xv6_rust_idestart_test() {
    let failure = c"idestart check: validate geometry and encode the IDE sector, drive, and opcode";
    for (block, blocks, sectors, device, dirty, expected) in [
        (10, 10, 9, 0, false, Err(1)),
        (9, 10, 8, 0, false, Err(2)),
        (0x123, 1000, 1, 0, false, Ok([1, 0x23, 1, 0, 0xe0, 0x20])),
        (0x123, 1000, 1, 1, true, Ok([1, 0x23, 1, 0, 0xf0, 0x30])),
        (
            0x1122_3344,
            u32::MAX,
            3,
            3,
            false,
            Ok([3, 0xcc, 0x99, 0x66, 0xf3, 0xc4]),
        ),
        (
            0x8000_0001,
            u32::MAX,
            2,
            2,
            true,
            Ok([2, 2, 0, 0, 0xe0, 0xc5]),
        ),
        (17, 100, 0, 1, true, Ok([0, 0, 0, 0, 0xf0, 0xc5])),
    ] {
        require(
            generated_idestart::idestart(block, blocks, sectors, device, dirty) == expected,
            failure,
        );
    }
}
