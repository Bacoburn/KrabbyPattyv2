use core::cell::Cell;
#[cfg(any(xv6_rust_consolewrite, xv6_rust_consoleread))]
use core::ffi::c_char;

use super::kernel_inode_io::require;

#[path = "uartgetc.rs"]
#[forbid(unsafe_code)]
mod generated_uartgetc;

#[cfg(xv6_rust_uartputc)]
#[path = "uartputc.rs"]
#[forbid(unsafe_code)]
mod generated_uartputc;

#[cfg(xv6_rust_uartinit)]
#[path = "uartinit.rs"]
#[forbid(unsafe_code)]
mod generated_uartinit;

#[cfg(xv6_rust_kbdgetc)]
#[path = "kbdgetc.rs"]
#[forbid(unsafe_code)]
mod generated_kbdgetc;

#[cfg(xv6_rust_cgaputc)]
#[path = "cgaputc.rs"]
#[forbid(unsafe_code)]
mod generated_cgaputc;

#[cfg(xv6_rust_consputc)]
#[path = "consputc.rs"]
#[forbid(unsafe_code)]
mod generated_consputc;

#[cfg(xv6_rust_printint)]
#[path = "printint.rs"]
#[forbid(unsafe_code)]
mod generated_printint;

#[cfg(xv6_rust_consolewrite)]
#[path = "consolewrite.rs"]
#[forbid(unsafe_code)]
mod generated_consolewrite;

#[cfg(xv6_rust_consoleread)]
#[path = "consoleread.rs"]
#[forbid(unsafe_code)]
mod generated_consoleread;

#[cfg(xv6_rust_consoleintr)]
#[derive(Debug, PartialEq, Eq)]
pub enum InputAction {
    Ignore,
    Dump,
    Erase(u32),
    Append(u8, bool),
}

#[cfg(xv6_rust_consoleintr)]
#[forbid(unsafe_code)]
mod generated_consoleintr {
    use super::InputAction;
    include!("consoleintr.rs");
}

/// # Safety
/// The callbacks read the serial line status and receive-data register.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_uartgetc(
    present: i32,
    status: unsafe extern "C" fn() -> u8,
    read: unsafe extern "C" fn() -> u8,
) -> i32 {
    generated_uartgetc::uartgetc(present != 0, || unsafe { status() }, || unsafe { read() })
}

/// # Safety
/// C's callbacks poll the serial transmitter, delay, and write one byte.
#[cfg(xv6_rust_uartputc)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_uartputc(
    present: i32,
    byte: i32,
    status: unsafe extern "C" fn() -> u8,
    delay: unsafe extern "C" fn(),
    write: unsafe extern "C" fn(i32),
) {
    generated_uartputc::uartputc(
        present != 0,
        byte,
        || unsafe { status() },
        || unsafe { delay() },
        |value| unsafe { write(value) },
    );
}

/// # Safety
/// C supplies callbacks to program the UART and read its line status.
#[cfg(xv6_rust_uartinit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_uartinit(
    write: unsafe extern "C" fn(u16, u8),
    status: unsafe extern "C" fn() -> u8,
) -> i32 {
    i32::from(generated_uartinit::uartinit(
        |offset, value| {
            require(offset <= 4, c"uartinit: invalid register offset");
            unsafe { write(offset, value) };
        },
        || unsafe { status() },
    ))
}

/// # Safety
/// The console lock is held. shift is writable, the immutable tables hold
/// 256 bytes each, and lookup accepts map indexes below four.
#[cfg(xv6_rust_kbdgetc)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_kbdgetc(
    data: u8,
    shift: *mut u32,
    shiftcode: *const [u8; 256],
    togglecode: *const [u8; 256],
    lookup: unsafe extern "C" fn(u8, u8) -> u8,
) -> u8 {
    let (next, character) = generated_kbdgetc::kbdgetc(
        data,
        unsafe { *shift },
        unsafe { &*shiftcode },
        unsafe { &*togglecode },
        |map, code| {
            require(map < 4, c"kbdgetc: invalid character map index");
            unsafe { lookup(map, code) }
        },
    );
    unsafe { *shift = next };
    character
}

/// # Safety
/// glyph is a writable C output pointer.
#[cfg(xv6_rust_cgaputc)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_cgaputc(position: i32, character: i32, glyph: *mut i32) -> i32 {
    let (next, value) = generated_cgaputc::cgaputc(position, character);
    unsafe { *glyph = value.map_or(-1, i32::from) };
    next
}

/// # Safety
/// C's callbacks write to the serial port and display under the original locks.
#[cfg(xv6_rust_consputc)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_consputc(
    character: i32,
    serial: unsafe extern "C" fn(i32),
    display: unsafe extern "C" fn(i32),
) {
    generated_consputc::consputc(
        character,
        |value| unsafe { serial(value) },
        |value| unsafe { display(value) },
    );
}

/// # Safety
/// emit is the original console output routine and base is 10 or 16.
#[cfg(xv6_rust_printint)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_printint(
    value: i32,
    base: u32,
    signed: i32,
    emit: unsafe extern "C" fn(i32),
) {
    generated_printint::printint(value, base, signed != 0, |byte| unsafe { emit(byte) });
}

/// # Safety
/// C holds the console lock and read can read the count bytes from buffer.
#[cfg(xv6_rust_consolewrite)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_consolewrite(
    buffer: *const c_char,
    count: i32,
    read: unsafe extern "C" fn(*const c_char, usize) -> u8,
    emit: unsafe extern "C" fn(i32),
) -> i32 {
    generated_consolewrite::consolewrite(
        count,
        |index| {
            require(
                index < count.max(0) as usize,
                c"consolewrite: read outside buffer",
            );
            unsafe { read(buffer, index) }
        },
        |byte| unsafe { emit(byte) },
    )
}

/// # Safety
/// C holds the console lock. pop and undo_eof modify the input queue.
/// store can write within the count bytes of buffer.
#[cfg(xv6_rust_consoleread)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_consoleread(
    buffer: *mut c_char,
    count: i32,
    pop: unsafe extern "C" fn() -> i32,
    undo_eof: unsafe extern "C" fn(),
    store: unsafe extern "C" fn(*mut c_char, usize, u8),
) -> i32 {
    generated_consoleread::consoleread(
        count,
        || u8::try_from(unsafe { pop() }).ok(),
        || unsafe { undo_eof() },
        |index, byte| {
            require(
                index < count.max(0) as usize,
                c"consoleread: write outside buffer",
            );
            unsafe { store(buffer, index, byte) };
        },
    )
}

/// # Safety
/// C holds the console lock. peek reads a slot in the edit buffer, and value
/// is writable. The return codes match C's console_action enum.
#[cfg(xv6_rust_consoleintr)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_consoleintr(
    character: i32,
    read: u32,
    committed: u32,
    edit: u32,
    peek: unsafe extern "C" fn(u32) -> u8,
    value: *mut u32,
) -> i32 {
    let uncommitted = edit.wrapping_sub(committed);
    match generated_consoleintr::consoleintr(character, read, committed, edit, |index| {
        require(
            index.wrapping_sub(committed) < uncommitted,
            c"consoleintr: peek outside edited suffix",
        );
        unsafe { peek(index) }
    }) {
        InputAction::Ignore => 0,
        InputAction::Dump => 1,
        InputAction::Erase(target) => {
            require(
                target.wrapping_sub(committed) < uncommitted,
                c"consoleintr: erase only uncommitted input",
            );
            unsafe { *value = target };
            2
        }
        InputAction::Append(byte, commit) => {
            require(
                edit.wrapping_sub(read) < 128,
                c"consoleintr: append only with room in input buffer",
            );
            unsafe { *value = u32::from(byte) };
            if commit {
                4
            } else {
                3
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn xv6_rust_uartgetc_test() {
    let failure = c"uartgetc check: read data only after a present UART reports ready";
    for (present, status, expected, calls) in [
        (false, 0xff, -1, 0),
        (true, 0x20, -1, 1),
        (true, 0x01, 255, 2),
    ] {
        let phase = Cell::new(0);
        let actual = generated_uartgetc::uartgetc(
            present,
            || {
                require(phase.replace(1) == 0 && present, failure);
                status
            },
            || {
                require(phase.replace(2) == 1 && status & 1 != 0, failure);
                255
            },
        );
        require(actual == expected && phase.get() == calls, failure);
    }
}

#[cfg(xv6_rust_uartputc)]
#[no_mangle]
pub extern "C" fn xv6_rust_uartputc_test() {
    let failure = c"uartputc check: poll at most 128 times, delay on misses, then write once";
    for (present, ready, polls, delays) in [
        (false, 1, 0, 0),
        (true, 1, 1, 0),
        (true, 3, 3, 2),
        (true, 128, 128, 127),
        (true, 129, 128, 128),
    ] {
        let checks = Cell::new(0);
        let waits = Cell::new(0);
        let written = Cell::new(false);
        generated_uartputc::uartputc(
            present,
            0x1ff,
            || {
                let next = checks.get() + 1;
                require(
                    !written.get() && next <= polls && next == waits.get() + 1,
                    failure,
                );
                checks.set(next);
                if next == ready {
                    0xa0
                } else {
                    0x01
                }
            },
            || {
                let next = waits.get() + 1;
                require(
                    !written.get() && next == checks.get() && next <= delays,
                    failure,
                );
                waits.set(next);
            },
            |value| {
                require(
                    value == 0x1ff && checks.get() == polls && waits.get() == delays,
                    failure,
                );
                written.set(true);
            },
        );
        require(
            checks.get() == polls && waits.get() == delays && written.get() == present,
            failure,
        );
    }
}

#[cfg(xv6_rust_uartinit)]
#[no_mangle]
pub extern "C" fn xv6_rust_uartinit_test() {
    let failure = c"uartinit check: program the UART in order before reading presence";
    let expected = [(2, 0), (3, 0x80), (0, 12), (1, 0), (3, 3), (4, 0), (1, 1)];
    for status in [0, 0xfe, 0xff] {
        let phase = Cell::new(0);
        let found = generated_uartinit::uartinit(
            |offset, byte| {
                let index = phase.get();
                require(expected.get(index) == Some(&(offset, byte)), failure);
                phase.set(index + 1);
            },
            || {
                require(phase.replace(expected.len() + 1) == expected.len(), failure);
                status
            },
        );
        require(
            found == (status != 0xff) && phase.get() == expected.len() + 1,
            failure,
        );
    }
}

#[cfg(xv6_rust_kbdgetc)]
#[no_mangle]
pub extern "C" fn xv6_rust_kbdgetc_test() {
    extern "C" {
        fn cprintf(format: *const core::ffi::c_char, ...);
    }

    let mut shifts = [0; 256];
    shifts[0x2a] = 1;
    shifts[0x9d] = 2;
    let mut toggles = [0; 256];
    toggles[0x3a] = 8;
    for (data, shift, next, character, lookup) in [
        (0xe0, 11, 75, 0, None),
        (0xaa, 9, 8, 0, None),
        (0x9d, 67, 1, 0, None),
        (0x1d, 64, 2, 0, Some((2, 0x9d, 0))),
        (0x48, 64, 0, 0xe2, Some((0, 0xc8, 0xe2))),
        (0x2a, 0, 1, 0, Some((1, 0x2a, 0))),
        (0x3a, 0, 8, 0, Some((0, 0x3a, 0))),
        (0x3a, 9, 1, 0, Some((1, 0x3a, 0))),
        (0x1e, 8, 8, b'A', Some((0, 0x1e, b'a'))),
        (0x1e, 9, 9, b'a', Some((1, 0x1e, b'A'))),
        (0x02, 8, 8, b'1', Some((0, 0x02, b'1'))),
    ] {
        let actual_lookup = Cell::new(None);
        let actual = generated_kbdgetc::kbdgetc(data, shift, &shifts, &toggles, |map, index| {
            actual_lookup.set(Some((map, index)));
            lookup.map_or(0, |(_, _, byte)| byte)
        });
        let expected_lookup = lookup.map(|(map, index, _)| (map, index));
        if actual != (next, character) || actual_lookup.get() != expected_lookup {
            let encode_lookup = |call: Option<(u8, u8)>| {
                call.map_or(-1, |(map, index)| (i32::from(map) << 8) | i32::from(index))
            };
            // SAFETY: The format is NUL-terminated and all arguments are 32 bits.
            unsafe {
                cprintf(
                    c"kbdgetc data=0x%x state=0x%x: expected (0x%x, 0x%x), got (0x%x, 0x%x)\n"
                        .as_ptr(),
                    u32::from(data),
                    shift,
                    next,
                    u32::from(character),
                    actual.0,
                    u32::from(actual.1),
                );
                cprintf(
                    c"kbdgetc lookup (map * 256 + index, -1 means no call): expected %d, got %d\n"
                        .as_ptr(),
                    encode_lookup(expected_lookup),
                    encode_lookup(actual_lookup.get()),
                );
            }
            require(
                false,
                c"kbdgetc check: returned state, character, or lookup differs",
            );
        }
    }
}

#[cfg(xv6_rust_cgaputc)]
#[no_mangle]
pub extern "C" fn xv6_rust_cgaputc_test() {
    let failure = c"cgaputc check: advance by row, bound backspace, and encode a normal glyph";
    for (position, character, expected) in [
        (0, 0x100, (0, None)),
        (80, 0x100, (79, None)),
        (79, 10, (80, None)),
        (80, 10, (160, None)),
        (1919, 0x1ff, (1920, Some(0x07ff))),
        (9, -1, (10, Some(0x07ff))),
        (9, 13, (10, Some(0x070d))),
    ] {
        require(
            generated_cgaputc::cgaputc(position, character) == expected,
            failure,
        );
    }
}

#[cfg(xv6_rust_consputc)]
#[no_mangle]
pub extern "C" fn xv6_rust_consputc_test() {
    for (character, expected, serial_failure) in [
        (
            0x100,
            &[8, 32, 8][..],
            c"consputc check: 0x100 sends exactly 8, 32, 8 to serial",
        ),
        (
            8,
            &[8][..],
            c"consputc check: ASCII 8 sends only 8 to serial",
        ),
        (
            0x1ff,
            &[0x1ff][..],
            c"consputc check: serial gets the full 0x1ff, including the high bits",
        ),
        (
            10,
            &[10][..],
            c"consputc check: newline sends only 10 to serial",
        ),
    ] {
        let sends = Cell::new(0);
        let draws = Cell::new(false);
        generated_consputc::consputc(
            character,
            |value| {
                let index = sends.get();
                require(!draws.get(), c"consputc check: serial comes before display");
                require(expected.get(index) == Some(&value), serial_failure);
                sends.set(index + 1);
            },
            |value| {
                require(sends.get() == expected.len(), serial_failure);
                require(
                    value == character,
                    c"consputc check: display gets the original i32",
                );
                draws.set(true);
            },
        );
        require(sends.get() == expected.len(), serial_failure);
        require(draws.get(), c"consputc check: call display once");
    }
}

#[cfg(xv6_rust_printint)]
#[no_mangle]
pub extern "C" fn xv6_rust_printint_test() {
    let failure = c"printint check: preserve sign, unsigned bits, and lowercase digit order";
    for (value, base, signed, expected) in [
        (0, 10, true, &b"0"[..]),
        (-12, 10, true, &b"-12"[..]),
        (i32::MIN, 10, true, &b"-2147483648"[..]),
        (-1, 16, false, &b"ffffffff"[..]),
        (-1, 10, false, &b"4294967295"[..]),
        (0x1a20, 16, false, &b"1a20"[..]),
    ] {
        let mut index = 0;
        generated_printint::printint(value, base, signed, |byte| {
            require(
                expected.get(index).copied().map(i32::from) == Some(byte),
                failure,
            );
            index += 1;
        });
        require(index == expected.len(), failure);
    }
}

#[cfg(xv6_rust_consolewrite)]
#[no_mangle]
pub extern "C" fn xv6_rust_consolewrite_test() {
    let failure = c"consolewrite check: read and emit each unsigned byte in order";
    let bytes = [0xff, 0, 10];
    for count in [-1, 0, 1, 3] {
        let step = Cell::new(0);
        let actual = generated_consolewrite::consolewrite(
            count,
            |index| {
                require(
                    index < count.max(0) as usize && index * 2 == step.get(),
                    failure,
                );
                step.set(step.get() + 1);
                bytes[index]
            },
            |byte| {
                let index = step.get() / 2;
                require(
                    bytes.get(index).copied().map(i32::from) == Some(byte) && step.get() % 2 == 1,
                    failure,
                );
                step.set(step.get() + 1);
            },
        );
        require(
            actual == count && step.get() == 2 * count.max(0) as usize,
            failure,
        );
    }
}

#[cfg(xv6_rust_consoleread)]
#[no_mangle]
pub extern "C" fn xv6_rust_consoleread_test() {
    let failure = c"consoleread check: stop at newline or EOF, replay EOF, and propagate kill";
    for (count, input, expected, result, replay) in [
        (-1, &[][..], &b""[..], 0, false),
        (0, &[][..], &b""[..], 0, false),
        (4, &[Some(4)][..], &b""[..], 0, false),
        (4, &[Some(b'a'), Some(4)][..], &b"a"[..], 1, true),
        (8, &[Some(0xff), Some(10)][..], &b"\xff\n"[..], 2, false),
        (1, &[Some(b'x')][..], &b"x"[..], 1, false),
        (8, &[Some(b'x'), None][..], &b"x"[..], -1, false),
    ] {
        let reads = Cell::new(0);
        let stores = Cell::new(0);
        let undone = Cell::new(false);
        let actual = generated_consoleread::consoleread(
            count,
            || {
                let index = reads.get();
                require(index < input.len() && index == stores.get(), failure);
                reads.set(index + 1);
                input[index]
            },
            || {
                require(
                    replay && reads.get() == input.len() && stores.get() == expected.len(),
                    failure,
                );
                undone.set(true);
            },
            |index, byte| {
                require(
                    index == stores.get()
                        && reads.get() == index + 1
                        && expected.get(index) == Some(&byte),
                    failure,
                );
                stores.set(index + 1);
            },
        );
        require(
            actual == result
                && reads.get() == input.len()
                && stores.get() == expected.len()
                && undone.get() == replay,
            failure,
        );
    }
}

#[cfg(xv6_rust_consoleintr)]
#[no_mangle]
pub extern "C" fn xv6_rust_consoleintr_test() {
    use InputAction::*;

    extern "C" {
        fn cprintf(format: *const core::ffi::c_char, ...);
    }

    for (character, read, committed, edit, expected, peeks) in [
        (16, 0, 128, 128, Dump, &[][..]),
        (0, 0, 0, 0, Ignore, &[][..]),
        (b'x' as i32, 0, 15, 128, Ignore, &[][..]),
        (b'x' as i32, 0, 15, 127, Append(b'x', true), &[][..]),
        (13, 0, 0, 0, Append(10, true), &[][..]),
        (4, 5, 5, 6, Append(4, true), &[][..]),
        (0xff, 1, 2, 3, Append(0xff, false), &[][..]),
        (8, 0, 0, 0, Ignore, &[][..]),
        (8, u32::MAX - 1, u32::MAX, 0, Erase(u32::MAX), &[][..]),
        (127, 3, 5, 6, Erase(5), &[][..]),
        (21, 0, 3, 3, Ignore, &[][..]),
        (21, 0, 3, 4, Ignore, &[(3, 10)][..]),
        (21, 0, 2, 6, Erase(4), &[(5, b'z'), (4, b'y'), (3, 10)][..]),
        (
            21,
            u32::MAX - 3,
            u32::MAX,
            1,
            Erase(u32::MAX),
            &[(0, b'y'), (u32::MAX, b'x')][..],
        ),
        (
            b'z' as i32,
            u32::MAX - 126,
            u32::MAX - 22,
            0,
            Append(b'z', true),
            &[][..],
        ),
    ] {
        let print_case = || {
            // SAFETY: The format is NUL-terminated and all arguments are 32 bits.
            unsafe {
                cprintf(
                    c"consoleintr character=0x%x read=0x%x committed=0x%x edit=0x%x\n".as_ptr(),
                    character,
                    read,
                    committed,
                    edit,
                );
            }
        };
        let mut index = 0;
        let actual = generated_consoleintr::consoleintr(character, read, committed, edit, |slot| {
            if let Some(&(expected_slot, byte)) = peeks.get(index) {
                if slot == expected_slot {
                    index += 1;
                    return byte;
                }
            }
            print_case();
            // SAFETY: The format is NUL-terminated and the slot is 32 bits.
            unsafe { cprintf(c"unexpected peek(0x%x)\n".as_ptr(), slot) };
            require(
                false,
                c"consoleintr check: unexpected peek during input edit",
            );
            0
        });
        if actual != expected || index != peeks.len() {
            print_case();
            let print_action = |label: &core::ffi::CStr, action| {
                // SAFETY: Both strings are NUL-terminated and the scalar arguments are 32 bits.
                unsafe {
                    match action {
                        Ignore => cprintf(c"%s Ignore\n".as_ptr(), label.as_ptr()),
                        Dump => cprintf(c"%s Dump\n".as_ptr(), label.as_ptr()),
                        Erase(target) => {
                            cprintf(c"%s Erase(0x%x)\n".as_ptr(), label.as_ptr(), target)
                        }
                        Append(byte, commit) => cprintf(
                            c"%s Append(0x%x, commit=%d)\n".as_ptr(),
                            label.as_ptr(),
                            u32::from(byte),
                            i32::from(commit),
                        ),
                    }
                }
            };
            print_action(c"expected", expected);
            print_action(c"got", actual);
            // SAFETY: The format is NUL-terminated and usize is 32 bits on the kernel target.
            unsafe {
                cprintf(
                    c"expected %d peeks, got %d\n".as_ptr(),
                    peeks.len() as i32,
                    index as i32,
                );
            }
            require(false, c"consoleintr check: action or peek count differs");
        }
    }
}
