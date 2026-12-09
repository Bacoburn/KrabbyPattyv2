#[cfg(xv6_rust_cprintf)]
use core::cell::Cell;
#[cfg(xv6_rust_cprintf)]
use core::ffi::{c_char, c_void};

#[cfg(xv6_rust_cprintf)]
use super::kernel_inode_io::require;

#[cfg(xv6_rust_cprintf)]
#[path = "cprintf.rs"]
#[forbid(unsafe_code)]
mod generated_cprintf;
#[path = "microdelay.rs"]
#[forbid(unsafe_code)]
mod generated_microdelay;
#[cfg(xv6_rust_panic)]
#[path = "panic.rs"]
#[forbid(unsafe_code)]
mod generated_panic;
#[cfg(xv6_rust_procdump)]
#[path = "procdump.rs"]
#[forbid(unsafe_code)]
mod generated_procdump;
#[cfg(xv6_rust_sys_exit)]
#[path = "sys_exit.rs"]
#[forbid(unsafe_code)]
mod generated_sys_exit;
#[cfg(xv6_rust_sys_fork)]
#[path = "sys_fork.rs"]
#[forbid(unsafe_code)]
mod generated_sys_fork;
#[cfg(xv6_rust_sys_getpid)]
#[path = "sys_getpid.rs"]
#[forbid(unsafe_code)]
mod generated_sys_getpid;
#[cfg(xv6_rust_sys_wait)]
#[path = "sys_wait.rs"]
#[forbid(unsafe_code)]
mod generated_sys_wait;

#[no_mangle]
pub extern "C" fn xv6_rust_microdelay(us: i32) {
    generated_microdelay::microdelay(us);
}

/// C owns the console lock, live variadic arguments, and format cursor.
#[cfg(xv6_rust_cprintf)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_cprintf(
    format: *mut c_void,
    read: unsafe extern "C" fn(*mut c_void) -> u8,
    put: unsafe extern "C" fn(i32),
    print_integer: unsafe extern "C" fn(*mut c_void, u32, i32),
    print_string: unsafe extern "C" fn(*mut c_void),
) {
    generated_cprintf::cprintf(
        || unsafe { read(format) },
        |byte| unsafe { put(i32::from(byte)) },
        |base, signed| unsafe { print_integer(format, base, i32::from(signed)) },
        || unsafe { print_string(format) },
    );
}

/// C passes the original panic frame and the emergency console operations.
#[cfg(xv6_rust_panic)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_panic(
    message: *mut c_char,
    frame: *mut c_void,
    disable_interrupts: unsafe extern "C" fn(),
    disable_console_locking: unsafe extern "C" fn(),
    print_message: unsafe extern "C" fn(*mut c_char),
    capture_stack: unsafe extern "C" fn(*mut c_void, *mut u32),
    print_pc: unsafe extern "C" fn(u32),
    freeze_console: unsafe extern "C" fn(),
) {
    generated_panic::panic(
        || unsafe { disable_interrupts() },
        || unsafe { disable_console_locking() },
        || unsafe { print_message(message) },
        || {
            let mut pcs = [0; 10];
            unsafe { capture_stack(frame, pcs.as_mut_ptr()) };
            pcs
        },
        |pc| unsafe { print_pc(pc) },
        || unsafe { freeze_console() },
    );
}

/// C supplies the process table size and the unlocked diagnostic operations.
#[cfg(xv6_rust_procdump)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_procdump(
    count: u32,
    read_state: unsafe extern "C" fn(u32) -> i32,
    print_process: unsafe extern "C" fn(u32, *const c_char),
    read_stack: unsafe extern "C" fn(u32, *mut u32),
    print_pc: unsafe extern "C" fn(u32),
    end_line: unsafe extern "C" fn(),
) {
    let index = |index: usize| {
        require(
            index < count as usize,
            c"procdump: process index out of bounds",
        );
        index as u32
    };
    generated_procdump::procdump(
        count as usize,
        |slot| unsafe { read_state(index(slot)) },
        |slot, state| unsafe { print_process(index(slot), state.as_ptr()) },
        |slot| {
            let mut pcs = [0; 10];
            unsafe { read_stack(index(slot), pcs.as_mut_ptr()) };
            pcs
        },
        |pc| unsafe { print_pc(pc) },
        || unsafe { end_line() },
    );
}

/// C supplies xv6's fork operation.
#[cfg(xv6_rust_sys_fork)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_fork(fork: unsafe extern "C" fn() -> i32) -> i32 {
    generated_sys_fork::sys_fork(|| unsafe { fork() })
}

/// C supplies xv6's wait operation.
#[cfg(xv6_rust_sys_wait)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_wait(wait: unsafe extern "C" fn() -> i32) -> i32 {
    generated_sys_wait::sys_wait(|| unsafe { wait() })
}

/// C supplies a reader for the current process's PID.
#[cfg(xv6_rust_sys_getpid)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_getpid(read_pid: unsafe extern "C" fn() -> i32) -> i32 {
    generated_sys_getpid::sys_getpid(|| unsafe { read_pid() })
}

/// C supplies xv6's process exit operation.
#[cfg(xv6_rust_sys_exit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_exit(exit: unsafe extern "C" fn()) -> i32 {
    generated_sys_exit::sys_exit(|| unsafe { exit() })
}

#[no_mangle]
pub extern "C" fn xv6_rust_microdelay_test() {
    for us in [0, 1, 200, -1, i32::MAX] {
        generated_microdelay::microdelay(us);
    }
}

#[cfg(xv6_rust_cprintf)]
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

#[cfg(xv6_rust_cprintf)]
#[no_mangle]
pub extern "C" fn xv6_rust_cprintf_test() {
    #[derive(PartialEq)]
    enum Output {
        Byte(u8),
        Integer(u32, bool),
        String,
    }
    use Output::*;
    let failure =
        c"cprintf check: preserve format byte order and consume only supported conversions";
    for (format, expected) in [
        (&b"\0"[..], &[][..]),
        (
            &b"a%d%x%p%s%%%z\xff%\0"[..],
            &[
                Byte(b'a'),
                Integer(10, true),
                Integer(16, false),
                Integer(16, false),
                String,
                Byte(b'%'),
                Byte(b'%'),
                Byte(b'z'),
                Byte(0xff),
            ][..],
        ),
    ] {
        check_order(expected, failure, |record| {
            let mut input = format.iter().copied();
            generated_cprintf::cprintf(
                || {
                    let byte = input.next();
                    require(byte.is_some(), failure);
                    byte.unwrap_or(0)
                },
                |byte| record(Byte(byte)),
                |base, signed| record(Integer(base, signed)),
                || record(String),
            );
            require(input.next().is_none(), failure);
        });
    }
}

#[cfg(xv6_rust_panic)]
#[no_mangle]
pub extern "C" fn xv6_rust_panic_test() {
    let failure = c"panic check: disable interrupts and locking, print every PC, then freeze";
    let pcs = [7, 8, 0, 3, 0, 0, 0, 0, 0, 4];
    let expected = [10, 11, 12, 13, 7, 8, 0, 3, 0, 0, 0, 0, 0, 4, 14];
    check_order(&expected, failure, |record| {
        generated_panic::panic(
            || record(10),
            || record(11),
            || record(12),
            || {
                record(13);
                pcs
            },
            record,
            || record(14),
        );
    });
}

#[cfg(xv6_rust_procdump)]
#[no_mangle]
pub extern "C" fn xv6_rust_procdump_test() {
    #[derive(PartialEq)]
    enum Event {
        Read(usize),
        Process(usize, &'static core::ffi::CStr),
        Stack(usize),
        Pc(u32),
        End,
    }
    use Event::*;
    let failure =
        c"procdump check: skip unused processes, preserve labels and order, stop traces at zero";
    let states = [0, 1, 2, 3, 4, 5, -1, 6];
    let expected = [
        Read(0),
        Read(1),
        Process(1, c"embryo"),
        End,
        Read(2),
        Process(2, c"sleep "),
        Stack(2),
        Pc(23),
        Pc(25),
        End,
        Read(3),
        Process(3, c"runble"),
        End,
        Read(4),
        Process(4, c"run   "),
        End,
        Read(5),
        Process(5, c"zombie"),
        End,
        Read(6),
        Process(6, c"???"),
        End,
        Read(7),
        Process(7, c"???"),
        End,
    ];
    check_order(&expected, failure, |record| {
        generated_procdump::procdump(
            states.len(),
            |slot| {
                record(Read(slot));
                states[slot]
            },
            |slot, state| record(Process(slot, state)),
            |slot| {
                record(Stack(slot));
                [23, 25, 0, 29, 0, 0, 0, 0, 0, 0]
            },
            |pc| record(Pc(pc)),
            || record(End),
        );
    });
}

#[cfg(xv6_rust_sys_fork)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_fork_test() {
    let failure = c"sys_fork check: call fork once and return its result";
    for expected in [-1, 0, 29] {
        check_order(&[()], failure, |record| {
            let result = generated_sys_fork::sys_fork(|| {
                record(());
                expected
            });
            require(result == expected, failure);
        });
    }
}

#[cfg(xv6_rust_sys_wait)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_wait_test() {
    let failure = c"sys_wait check: call wait once and return its result";
    for expected in [-1, 31] {
        check_order(&[()], failure, |record| {
            let result = generated_sys_wait::sys_wait(|| {
                record(());
                expected
            });
            require(result == expected, failure);
        });
    }
}

#[cfg(xv6_rust_sys_getpid)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_getpid_test() {
    let failure = c"sys_getpid check: read the current process ID once and return it unchanged";
    check_order(&[()], failure, |record| {
        let result = generated_sys_getpid::sys_getpid(|| {
            record(());
            0x1234_5678
        });
        require(result == 0x1234_5678, failure);
    });
}

#[cfg(xv6_rust_sys_exit)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_exit_test() {
    let failure = c"sys_exit check: call exit once and return zero if it returns";
    check_order(&[()], failure, |record| {
        let result = generated_sys_exit::sys_exit(|| record(()));
        require(result == 0, failure);
    });
}
