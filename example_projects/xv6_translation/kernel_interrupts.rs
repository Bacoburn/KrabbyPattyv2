use core::cell::Cell;

use super::kernel_inode_io::require;

#[cfg(xv6_rust_cmos_read)]
#[path = "cmos_read.rs"]
#[forbid(unsafe_code)]
mod generated_cmos_read;
#[cfg(xv6_rust_cmostime)]
#[path = "cmostime.rs"]
#[forbid(unsafe_code)]
mod generated_cmostime;
#[cfg(xv6_rust_cpuid)]
#[path = "cpuid.rs"]
#[forbid(unsafe_code)]
mod generated_cpuid;
#[cfg(xv6_rust_fill_rtcdate)]
#[path = "fill_rtcdate.rs"]
#[forbid(unsafe_code)]
mod generated_fill_rtcdate;
#[cfg(xv6_rust_idtinit)]
#[path = "idtinit.rs"]
#[forbid(unsafe_code)]
mod generated_idtinit;
#[cfg(xv6_rust_ioapicread)]
#[path = "ioapicread.rs"]
#[forbid(unsafe_code)]
mod generated_ioapicread;
#[cfg(xv6_rust_ioapicwrite)]
#[path = "ioapicwrite.rs"]
#[forbid(unsafe_code)]
mod generated_ioapicwrite;
#[cfg(xv6_rust_kbdintr)]
#[path = "kbdintr.rs"]
#[forbid(unsafe_code)]
mod generated_kbdintr;
#[path = "lapicw.rs"]
#[forbid(unsafe_code)]
mod generated_lapicw;
#[cfg(xv6_rust_uartintr)]
#[path = "uartintr.rs"]
#[forbid(unsafe_code)]
mod generated_uartintr;

/// C supplies the volatile register accesses for a mapped local APIC.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_lapicw(
    index: u32,
    value: u32,
    write: unsafe extern "C" fn(u32, u32),
    read: unsafe extern "C" fn(u32) -> u32,
) {
    generated_lapicw::lapicw(
        index,
        value,
        |index, value| unsafe { write(index, value) },
        |index| unsafe { read(index) },
    );
}

/// C supplies the selector and data accesses for a mapped I/O APIC.
#[cfg(xv6_rust_ioapicread)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_ioapicread(
    register: u32,
    select: unsafe extern "C" fn(u32),
    read_data: unsafe extern "C" fn() -> u32,
) -> u32 {
    generated_ioapicread::ioapicread(
        register,
        |index| unsafe { select(index) },
        || unsafe { read_data() },
    )
}

/// C supplies the selector and data accesses for a mapped I/O APIC.
#[cfg(xv6_rust_ioapicwrite)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_ioapicwrite(
    register: u32,
    value: u32,
    select: unsafe extern "C" fn(u32),
    write_data: unsafe extern "C" fn(u32),
) {
    generated_ioapicwrite::ioapicwrite(
        register,
        value,
        |index| unsafe { select(index) },
        |data| unsafe { write_data(data) },
    );
}

/// C supplies the CMOS port accesses and delay operation.
#[cfg(xv6_rust_cmos_read)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_cmos_read(
    register: u32,
    out: unsafe extern "C" fn(u16, u8),
    delay: unsafe extern "C" fn(i32),
    input: unsafe extern "C" fn(u16) -> u8,
) -> u32 {
    generated_cmos_read::cmos_read(
        register,
        |port, value| unsafe { out(port, value) },
        |duration| unsafe { delay(duration) },
        |port| unsafe { input(port) },
    )
}

#[cfg(xv6_rust_fill_rtcdate)]
type DateFields = [u32; 6];

/// `output` points to a writable xv6 rtcdate of six consecutive u32 fields.
#[cfg(xv6_rust_fill_rtcdate)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_fill_rtcdate(
    output: *mut DateFields,
    read: unsafe extern "C" fn(u32) -> u32,
) {
    let date = generated_fill_rtcdate::fill_rtcdate(|index| unsafe { read(index) });
    unsafe { *output = date };
}

/// C supplies the RTC operations and writable storage for six date fields.
#[cfg(xv6_rust_cmostime)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_cmostime(
    output: *mut DateFields,
    read: unsafe extern "C" fn(u32) -> u32,
    snapshot: unsafe extern "C" fn(*mut DateFields),
) {
    let date = generated_cmostime::cmostime(
        |index| unsafe { read(index) },
        || {
            let mut fields = [0; 6];
            unsafe { snapshot(&mut fields) };
            fields
        },
    );
    unsafe { *output = date };
}

/// The C callback loads the six-byte descriptor during the call.
#[cfg(xv6_rust_idtinit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_idtinit(
    base: u32,
    size: u32,
    load: unsafe extern "C" fn(*const u8),
) {
    let descriptor = generated_idtinit::idtinit(base, size);
    unsafe { load(descriptor.as_ptr()) };
}

#[cfg(xv6_rust_kbdintr)]
type ConsoleReader = unsafe extern "C" fn() -> i32;

/// C owns the keyboard reader and console interrupt handler.
#[cfg(xv6_rust_kbdintr)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_kbdintr(
    getter: ConsoleReader,
    dispatch: unsafe extern "C" fn(ConsoleReader),
) {
    generated_kbdintr::kbdintr(getter, |reader| unsafe { dispatch(reader) });
}

/// C owns the serial reader and console interrupt handler.
#[cfg(xv6_rust_uartintr)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_uartintr(
    getter: ConsoleReader,
    dispatch: unsafe extern "C" fn(ConsoleReader),
) {
    generated_uartintr::uartintr(getter, |reader| unsafe { dispatch(reader) });
}

#[cfg(xv6_rust_cpuid)]
#[no_mangle]
pub extern "C" fn xv6_rust_cpuid(current: u32, base: u32, stride: u32) -> i32 {
    generated_cpuid::cpuid(current, base, stride)
}

fn check_order<T: PartialEq>(
    expected: &[T],
    failure: &core::ffi::CStr,
    run: impl FnOnce(&dyn Fn(T)),
) {
    let next = Cell::new(0);
    run(&|event| {
        require(expected.get(next.get()) == Some(&event), failure);
        next.set(next.get() + 1);
    });
    require(next.get() == expected.len(), failure);
}

#[no_mangle]
pub extern "C" fn xv6_rust_lapicw_test() {
    let failure = c"lapicw check: write the original word then read the ID register to flush";
    let index = 0xf8;
    let value = 0xdead_beef;
    check_order(&[(index, Some(value)), (8, None)], failure, |record| {
        generated_lapicw::lapicw(
            index,
            value,
            |register, data| record((register, Some(data))),
            |register| {
                record((register, None));
                0x1234_5678
            },
        );
    });
}

#[cfg(xv6_rust_ioapicread)]
#[no_mangle]
pub extern "C" fn xv6_rust_ioapicread_test() {
    let failure =
        c"ioapicread check: select the original register before reading the full data word";
    check_order(&[Some(0x81), None], failure, |record| {
        let data = generated_ioapicread::ioapicread(
            0x81,
            |register| record(Some(register)),
            || {
                record(None);
                0x8000_05ae
            },
        );
        require(data == 0x8000_05ae, failure);
    });
}

#[cfg(xv6_rust_ioapicwrite)]
#[no_mangle]
pub extern "C" fn xv6_rust_ioapicwrite_test() {
    let failure =
        c"ioapicwrite check: select the original register before writing the full data word";
    check_order(&[(false, 0x12), (true, 0xcafe_fefe)], failure, |record| {
        generated_ioapicwrite::ioapicwrite(
            0x12,
            0xcafe_fefe,
            |register| record((false, register)),
            |value| record((true, value)),
        );
    });
}

#[cfg(xv6_rust_cmos_read)]
#[no_mangle]
pub extern "C" fn xv6_rust_cmos_read_test() {
    let failure = c"cmos_read check: write the low register byte to 0x70, delay, then read 0x71";
    check_order(&[(0x70, 0x89), (0, 200), (0x71, 0)], failure, |record| {
        let byte = generated_cmos_read::cmos_read(
            0x189,
            |port, value| record((port, i32::from(value))),
            |delay| record((0, delay)),
            |port| {
                record((port, 0));
                0xfe
            },
        );
        require(byte == 0xfe, failure);
    });
}

#[cfg(xv6_rust_fill_rtcdate)]
#[no_mangle]
pub extern "C" fn xv6_rust_fill_rtcdate_test() {
    let failure = c"fill_rtcdate check: read second, minute, hour, day, month, and year in order";
    check_order(&[0, 2, 4, 7, 8, 9], failure, |record| {
        let fields = generated_fill_rtcdate::fill_rtcdate(|index| {
            record(index);
            0x80 + index
        });
        require(fields == [0x80, 0x82, 0x84, 0x87, 0x88, 0x89], failure);
    });
}

#[cfg(xv6_rust_cmostime)]
#[no_mangle]
pub extern "C" fn xv6_rust_cmostime_test() {
    let failure = c"cmostime check: discard ongoing and changed snapshots, convert BCD, and normalize the year";
    let reading = [0x58, 0x59, 0x23, 0x31, 0x12, 0x26];
    let mut earlier = reading;
    earlier[5] -= 1;
    let first_status = Cell::new(true);
    let mut snapshots = [earlier, earlier, reading, reading, reading].into_iter();
    check_order(
        &[0x0b, 0xff, 0x0a, 0xff, 0x0a, 0xff, 0xff, 0x0a, 0xff],
        failure,
        |record| {
            let date = generated_cmostime::cmostime(
                |index| {
                    record(index);
                    if index == 0x0a && first_status.replace(false) {
                        0x80
                    } else {
                        0
                    }
                },
                || {
                    record(0xff);
                    snapshots.next().unwrap_or([0; 6])
                },
            );
            require(date == [58, 59, 23, 31, 12, 2026], failure);
        },
    );

    let reading = [58, 59, 23, 31, 12, 26];
    check_order(&[0x0b, 0xff, 0x0a, 0xff], failure, |record| {
        let date = generated_cmostime::cmostime(
            |index| {
                record(index);
                if index == 0x0b {
                    0x84
                } else {
                    0
                }
            },
            || {
                record(0xff);
                reading
            },
        );
        require(date == [58, 59, 23, 31, 12, 2026], failure);
    });
}

#[cfg(xv6_rust_idtinit)]
#[no_mangle]
pub extern "C" fn xv6_rust_idtinit_test() {
    let failure =
        c"idtinit check: encode the 16-bit limit followed by the 32-bit base in little endian";
    for (base, bytes, expected) in [
        (0x8040_c7a0, 0x800, [0xff, 0x07, 0xa0, 0xc7, 0x40, 0x80]),
        (0x00ff_b863, 1, [0, 0, 0x63, 0xb8, 0xff, 0]),
        (0x0123_4567, 0, [0xff, 0xff, 0x67, 0x45, 0x23, 0x01]),
        (0x89ab_cdef, 0x10002, [1, 0, 0xef, 0xcd, 0xab, 0x89]),
    ] {
        require(generated_idtinit::idtinit(base, bytes) == expected, failure);
    }
}

#[cfg(xv6_rust_kbdintr)]
#[no_mangle]
pub extern "C" fn xv6_rust_kbdintr_test() {
    let failure = c"kbdintr check: dispatch the original keyboard reader exactly once";
    check_order(&[17], failure, |record| {
        generated_kbdintr::kbdintr(17, record)
    });
}

#[cfg(xv6_rust_uartintr)]
#[no_mangle]
pub extern "C" fn xv6_rust_uartintr_test() {
    let failure = c"uartintr check: dispatch the original serial reader exactly once";
    check_order(&[91], failure, |record| {
        generated_uartintr::uartintr(91, record)
    });
}

#[cfg(xv6_rust_cpuid)]
#[no_mangle]
pub extern "C" fn xv6_rust_cpuid_test() {
    let failure = c"cpuid check: use the CPU array index and the supplied byte stride";
    for (base, stride, index) in [
        (0xf000_20c0, 176, 0),
        (0xf000_20c0, 176, 3),
        (0x8020_0000, 192, 7),
    ] {
        require(
            generated_cpuid::cpuid(base + index * stride, base, stride) == index as i32,
            failure,
        );
    }
}
