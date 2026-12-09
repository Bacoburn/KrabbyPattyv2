use core::cell::Cell;
#[cfg(any(xv6_rust_fetchstr, xv6_rust_argstr))]
use core::ffi::c_char;
use core::ffi::c_void;

use super::kernel_inode_io::require;

#[path = "wakeup.rs"]
#[forbid(unsafe_code)]
mod generated_wakeup;

#[cfg(xv6_rust_yield)]
#[path = "yield.rs"]
#[forbid(unsafe_code)]
mod generated_yield;

#[cfg(xv6_rust_myproc)]
#[path = "myproc.rs"]
#[forbid(unsafe_code)]
mod generated_myproc;

#[cfg(xv6_rust_sys_uptime)]
#[path = "sys_uptime.rs"]
#[forbid(unsafe_code)]
mod generated_sys_uptime;

#[cfg(xv6_rust_fetchint)]
#[path = "fetchint.rs"]
#[forbid(unsafe_code)]
mod generated_fetchint;

#[cfg(xv6_rust_argint)]
#[path = "argint.rs"]
#[forbid(unsafe_code)]
mod generated_argint;

#[cfg(xv6_rust_argptr)]
#[path = "argptr.rs"]
#[forbid(unsafe_code)]
mod generated_argptr;

#[cfg(xv6_rust_fetchstr)]
#[path = "fetchstr.rs"]
#[forbid(unsafe_code)]
mod generated_fetchstr;

#[cfg(xv6_rust_argstr)]
#[path = "argstr.rs"]
#[forbid(unsafe_code)]
mod generated_argstr;

#[cfg(xv6_rust_syscall)]
#[path = "syscall.rs"]
#[forbid(unsafe_code)]
mod generated_syscall;

extern "C" {
    fn acquire(lock: *mut c_void);
    fn release(lock: *mut c_void);
    #[cfg(xv6_rust_myproc)]
    fn pushcli();
    #[cfg(xv6_rust_myproc)]
    fn popcli();
    #[cfg(xv6_rust_argstr)]
    fn argint(n: i32, output: *mut i32) -> i32;
}

/// # Safety
/// C supplies the process-table lock and the existing wakeup1 callback.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_wakeup(
    lock: *mut c_void,
    channel: *mut c_void,
    wake: unsafe extern "C" fn(*mut c_void),
) {
    generated_wakeup::wakeup(
        || unsafe { acquire(lock) },
        || unsafe { wake(channel) },
        || unsafe { release(lock) },
    );
}

/// # Safety
/// C supplies the process-table lock and callbacks for the current process.
/// The scheduler returns with the lock held.
#[cfg(xv6_rust_yield)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_yield(
    lock: *mut c_void,
    runnable: unsafe extern "C" fn(),
    schedule: unsafe extern "C" fn(),
) {
    generated_yield::yield_cpu(
        || unsafe { acquire(lock) },
        || unsafe { runnable() },
        || unsafe { schedule() },
        || unsafe { release(lock) },
    );
}

/// # Safety
/// C's current callback reads this CPU's process with interrupts disabled.
#[cfg(xv6_rust_myproc)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_myproc(
    current: unsafe extern "C" fn() -> *mut c_void,
) -> *mut c_void {
    generated_myproc::myproc(
        || unsafe { pushcli() },
        || unsafe { current() },
        || unsafe { popcli() },
    )
}

/// # Safety
/// C supplies the tick lock and a callback that reads its protected counter.
#[cfg(xv6_rust_sys_uptime)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_uptime(
    lock: *mut c_void,
    ticks: unsafe extern "C" fn() -> u32,
) -> i32 {
    generated_sys_uptime::sys_uptime(
        || unsafe { acquire(lock) },
        || unsafe { ticks() },
        || unsafe { release(lock) },
    )
}

#[cfg(xv6_rust_fetchint)]
#[no_mangle]
pub extern "C" fn xv6_rust_fetchint(address: u32, limit: u32) -> i32 {
    i32::from(generated_fetchint::fetchint(address, limit))
}

#[cfg(xv6_rust_argint)]
#[no_mangle]
pub extern "C" fn xv6_rust_argint(esp: u32, argument: i32) -> u32 {
    generated_argint::argint(esp, argument)
}

#[cfg(xv6_rust_argptr)]
#[no_mangle]
pub extern "C" fn xv6_rust_argptr(address: i32, length: i32, limit: u32) -> i32 {
    i32::from(generated_argptr::argptr(address, length, limit))
}

/// # Safety
/// output is a writable C pointer slot. read reads a byte of the current
/// process's userspace at the supplied address.
#[cfg(xv6_rust_fetchstr)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_fetchstr(
    start: u32,
    limit: u32,
    output: *mut *mut c_char,
    read: unsafe extern "C" fn(u32) -> u8,
) -> i32 {
    let published = Cell::new(false);
    generated_fetchstr::fetchstr(
        start,
        limit,
        || {
            require(start < limit, c"fetchstr: invalid start for output pointer");
            unsafe { *output = start as *mut c_char };
            published.set(true);
        },
        |address| {
            require(
                published.get() && (start..limit).contains(&address),
                c"fetchstr: read outside the published user range",
            );
            unsafe { read(address) }
        },
    )
}

/// # Safety
/// output is a writable C pointer slot. fetch is C's fetchstr operation.
#[cfg(xv6_rust_argstr)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_argstr(
    n: i32,
    output: *mut *mut c_char,
    fetch: unsafe extern "C" fn(u32, *mut *mut c_char) -> i32,
) -> i32 {
    let argument = Cell::new(None);
    generated_argstr::argstr(
        || {
            let mut address = 0;
            let found = (unsafe { argint(n, &mut address) } >= 0).then_some(address);
            argument.set(found);
            found
        },
        |address| {
            require(
                argument.get().map(|value| value as u32) == Some(address),
                c"argstr: fetch only the address from argint",
            );
            unsafe { fetch(address, output) }
        },
    )
}

/// # Safety
/// present checks the C dispatch table at indexes strictly below slots.
#[cfg(xv6_rust_syscall)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_syscall(
    number: i32,
    slots: usize,
    present: unsafe extern "C" fn(usize) -> i32,
) -> usize {
    let available = Cell::new(None);
    let selected = generated_syscall::syscall(number, slots, |index| {
        require(
            number > 0 && index == number as usize && index < slots,
            c"syscall: check the requested slot inside the table",
        );
        let found = unsafe { present(index) != 0 };
        available.set(found.then_some(index));
        found
    });
    require(
        selected == available.get(),
        c"syscall: dispatch only the slot checked against the table",
    );
    selected.unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn xv6_rust_wakeup_test() {
    let failure = c"wakeup check: wake the channel under the process-table lock";
    let phase = Cell::new(0);
    generated_wakeup::wakeup(
        || require(phase.replace(1) == 0, failure),
        || require(phase.replace(2) == 1, failure),
        || require(phase.replace(3) == 2, failure),
    );
    require(phase.get() == 3, failure);
}

#[cfg(xv6_rust_yield)]
#[no_mangle]
pub extern "C" fn xv6_rust_yield_test() {
    let failure = c"yield check: make the process runnable and schedule before unlocking";
    let phase = Cell::new(0);
    generated_yield::yield_cpu(
        || require(phase.replace(1) == 0, failure),
        || require(phase.replace(2) == 1, failure),
        || require(phase.replace(3) == 2, failure),
        || require(phase.replace(4) == 3, failure),
    );
    require(phase.get() == 4, failure);
}

#[cfg(xv6_rust_myproc)]
#[no_mangle]
pub extern "C" fn xv6_rust_myproc_test() {
    let failure = c"myproc check: read under disabled interrupts and return the opaque process";
    for expected in [None, Some(719)] {
        let phase = Cell::new(0);
        let current = generated_myproc::myproc(
            || require(phase.replace(1) == 0, failure),
            || {
                require(phase.replace(2) == 1, failure);
                expected
            },
            || require(phase.replace(3) == 2, failure),
        );
        require(current == expected && phase.get() == 3, failure);
    }
}

#[cfg(xv6_rust_sys_uptime)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_uptime_test() {
    let failure = c"sys_uptime check: read ticks under lock and preserve all 32 bits";
    for ticks in [0, 123, 0x8000_0010, u32::MAX] {
        let phase = Cell::new(0);
        let actual = generated_sys_uptime::sys_uptime(
            || require(phase.replace(1) == 0, failure),
            || {
                require(phase.replace(2) == 1, failure);
                ticks
            },
            || require(phase.replace(3) == 2, failure),
        );
        require(actual == ticks as i32 && phase.get() == 3, failure);
    }
}

#[cfg(xv6_rust_fetchint)]
#[no_mangle]
pub extern "C" fn xv6_rust_fetchint_test() {
    let failure = c"fetchint check: accept exactly four bytes through the exclusive limit";
    for (address, limit, valid) in [
        (0, 0, false),
        (0, 3, false),
        (0, 4, true),
        (1, 5, true),
        (2, 5, false),
        (5, 5, false),
        (u32::MAX - 4, u32::MAX, true),
        (u32::MAX - 1, u32::MAX, false),
    ] {
        require(
            generated_fetchint::fetchint(address, limit) == valid,
            failure,
        );
    }
}

#[cfg(xv6_rust_argint)]
#[no_mangle]
pub extern "C" fn xv6_rust_argint_test() {
    let failure = c"argint check: skip the return PC and wrap 32-bit stack arithmetic";
    for (esp, argument, address) in [
        (0x1001, 0, 0x1005),
        (0x1001, 3, 0x1011),
        (0x1001, -1, 0x1001),
        (0, -2, u32::MAX - 3),
        (u32::MAX - 1, 2, 10),
        (17, i32::MAX, 17),
        (17, i32::MIN, 21),
    ] {
        require(generated_argint::argint(esp, argument) == address, failure);
    }
}

#[cfg(xv6_rust_argptr)]
#[no_mangle]
pub extern "C" fn xv6_rust_argptr_test() {
    let failure = c"argptr check: reject invalid starts and lengths and allow an exact end";
    for (address, length, limit, valid) in [
        (0, 0, 0, false),
        (0, 0, 1, true),
        (4, 0, 4, false),
        (1, -1, 8, false),
        (1, 7, 8, true),
        (1, 8, 8, false),
        (-1, 0, 0x8000_0000, false),
        (-2, 1, u32::MAX, true),
        (-2, 3, u32::MAX, false),
    ] {
        require(
            generated_argptr::argptr(address, length, limit) == valid,
            failure,
        );
    }
}

#[cfg(xv6_rust_fetchstr)]
#[no_mangle]
pub extern "C" fn xv6_rust_fetchstr_test() {
    let failure = c"fetchstr check: publish valid starts and read through the first NUL only";
    let data = [0xff, b'x', 0, b'y', 0];
    for (start, limit, result, reads) in [
        (0, 5, 2, 3),
        (2, 5, 0, 1),
        (3, 5, 1, 2),
        (1, 2, -1, 1),
        (5, 5, -1, 0),
        (u32::MAX, 5, -1, 0),
    ] {
        let published = Cell::new(false);
        let next = Cell::new(start);
        let actual = generated_fetchstr::fetchstr(
            start,
            limit,
            || require(!published.replace(true) && start < limit, failure),
            |address| {
                require(
                    published.get() && address == next.get() && address < limit,
                    failure,
                );
                next.set(address + 1);
                data[address as usize]
            },
        );
        require(
            published.get() == (start < limit) && next.get() - start == reads && actual == result,
            failure,
        );
    }
}

#[cfg(xv6_rust_argstr)]
#[no_mangle]
pub extern "C" fn xv6_rust_argstr_test() {
    let failure =
        c"argstr check: fetch only after a successful argument read and preserve its bits";
    for (address, fetched, expected) in [
        (None, 0, -1),
        (Some(0), 0, 0),
        (Some(-2), 27, 27),
        (Some(32), -1, -1),
    ] {
        let phase = Cell::new(0);
        let actual = generated_argstr::argstr(
            || {
                require(phase.replace(1) == 0, failure);
                address
            },
            |value| {
                require(
                    phase.replace(2) == 1 && address.map(|v| v as u32) == Some(value),
                    failure,
                );
                fetched
            },
        );
        let calls = if address.is_some() { 2 } else { 1 };
        require(actual == expected && phase.get() == calls, failure);
    }
}

#[cfg(xv6_rust_syscall)]
#[no_mangle]
pub extern "C" fn xv6_rust_syscall_test() {
    let failure = c"syscall check: dispatch only positive in-range populated slots";
    for (number, slots, present, expected, called) in [
        (-1, 8, true, None, false),
        (0, 8, true, None, false),
        (1, 0, true, None, false),
        (1, 8, true, Some(1), true),
        (5, 8, false, None, true),
        (7, 8, true, Some(7), true),
        (8, 8, true, None, false),
        (i32::MAX, 8, true, None, false),
    ] {
        let checked = Cell::new(false);
        let selected = generated_syscall::syscall(number, slots, |index| {
            require(
                !checked.replace(true) && called && index == number as usize,
                failure,
            );
            present
        });
        require(checked.get() == called && selected == expected, failure);
    }
}
