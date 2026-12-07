#[cfg(xv6_rust_fork)]
use core::{cell::Cell, ffi::c_void};

use super::kernel_inode_io::require;

#[path = "allocproc.rs"]
#[forbid(unsafe_code)]
mod generated_allocproc;

#[cfg(xv6_rust_fork)]
#[path = "fork.rs"]
#[forbid(unsafe_code)]
mod generated_fork;

#[cfg(xv6_rust_wait)]
#[path = "wait.rs"]
#[forbid(unsafe_code)]
mod generated_wait;

#[cfg(xv6_rust_wakeup1)]
#[path = "wakeup1.rs"]
#[forbid(unsafe_code)]
mod generated_wakeup1;

#[cfg(xv6_rust_kill)]
#[path = "kill.rs"]
#[forbid(unsafe_code)]
mod generated_kill;

#[cfg(xv6_rust_sched)]
#[path = "sched.rs"]
#[forbid(unsafe_code)]
mod generated_sched;

#[cfg(xv6_rust_scheduler)]
#[path = "scheduler.rs"]
#[forbid(unsafe_code)]
mod generated_scheduler;

#[cfg(xv6_rust_sleep)]
#[path = "sleep.rs"]
#[forbid(unsafe_code)]
mod generated_sleep;

#[cfg(xv6_rust_exit)]
#[path = "exit.rs"]
#[forbid(unsafe_code)]
mod generated_exit;

#[cfg(xv6_rust_sys_sbrk)]
#[path = "sys_sbrk.rs"]
#[forbid(unsafe_code)]
mod generated_sys_sbrk;

#[cfg(xv6_rust_sys_sleep)]
#[path = "sys_sleep.rs"]
#[forbid(unsafe_code)]
mod generated_sys_sleep;

#[cfg(xv6_rust_sys_kill)]
#[path = "sys_kill.rs"]
#[forbid(unsafe_code)]
mod generated_sys_kill;

/// # Safety
/// C holds the process-table lock and unused reads slots below slots.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_allocproc(
    slots: usize,
    unused: unsafe extern "C" fn(usize) -> i32,
) -> i32 {
    let selected = generated_allocproc::allocproc(slots, |index| {
        require(index < slots, c"allocproc: index outside process table");
        unsafe { unused(index) != 0 }
    });
    match selected {
        Some(index) => {
            require(
                index < slots,
                c"allocproc: selected index outside process table",
            );
            index as i32
        }
        None => -1,
    }
}

/// # Safety
/// work is C's exclusive fork state. The callbacks allocate a child
/// and copy a parent address space into that child.
#[cfg(xv6_rust_fork)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_fork(
    work: *mut c_void,
    allocate: unsafe extern "C" fn(*mut c_void) -> i32,
    copy_memory: unsafe extern "C" fn(*mut c_void) -> i32,
) -> i32 {
    let allocated = Cell::new(false);
    let copied = Cell::new(false);
    let result = generated_fork::fork(
        || {
            allocated.set(unsafe { allocate(work) } != 0);
            allocated.get()
        },
        || {
            require(allocated.get(), c"fork: copy requires an allocated child");
            copied.set(unsafe { copy_memory(work) } != 0);
            copied.get()
        },
    );
    require(
        result == copied.get(),
        c"fork: return the result of copying memory",
    );
    i32::from(result)
}

/// # Safety
/// C holds the process-table lock. parent is live and child reads only
/// the requested slot below slots.
#[cfg(xv6_rust_wait)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_wait(
    parent: *const c_void,
    slots: usize,
    killed: i32,
    child: unsafe extern "C" fn(*const c_void, usize) -> i32,
) -> i32 {
    let selected = generated_wait::wait(slots, killed != 0, |index| {
        require(index < slots, c"wait: index outside process table");
        match unsafe { child(parent, index) } {
            -1 => None,
            state => Some(state != 0),
        }
    });
    require(
        selected == -1 || selected == -2 || (selected >= 0 && (selected as usize) < slots),
        c"wait: expected a valid child index or wait decision",
    );
    selected
}

/// # Safety
/// C holds the process-table lock. The callbacks inspect or wake the
/// requested slot below slots for this channel.
#[cfg(xv6_rust_wakeup1)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_wakeup1(
    channel: *mut c_void,
    slots: usize,
    sleeping_here: unsafe extern "C" fn(*mut c_void, usize) -> i32,
    wake: unsafe extern "C" fn(*mut c_void, usize),
) {
    generated_wakeup1::wakeup1(
        slots,
        |index| {
            require(index < slots, c"wakeup1: index outside process table");
            unsafe { sleeping_here(channel, index) != 0 }
        },
        |index| {
            require(index < slots, c"wakeup1: wake index outside process table");
            unsafe { wake(channel, index) };
        },
    );
}

/// # Safety
/// C holds the process-table lock and process reads only slots below slots.
/// wake_out points to a writable C local.
#[cfg(xv6_rust_kill)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_kill(
    slots: usize,
    target: i32,
    process: unsafe extern "C" fn(usize, *mut i32) -> i32,
    wake_out: *mut i32,
) -> i32 {
    let Some((index, wake)) = generated_kill::kill(slots, target, |index| {
        require(index < slots, c"kill: index outside process table");
        let mut sleeping = 0;
        let pid = unsafe { process(index, &mut sleeping) };
        (pid, sleeping != 0)
    }) else {
        return -1;
    };
    require(index < slots, c"kill: selected index outside process table");
    unsafe { *wake_out = i32::from(wake) };
    index as i32
}

/// # Safety
/// The callbacks inspect the calling CPU and its currently scheduled process.
#[cfg(xv6_rust_sched)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sched(
    holds_table: i32,
    process: *const c_void,
    depth: unsafe extern "C" fn() -> i32,
    running: unsafe extern "C" fn(*const c_void) -> i32,
    interrupts: unsafe extern "C" fn() -> i32,
) -> i32 {
    generated_sched::sched(
        holds_table != 0,
        || unsafe { depth() },
        || unsafe { running(process) != 0 },
        || unsafe { interrupts() != 0 },
    )
}

/// # Safety
/// C holds the process-table lock and state reads slots below slots.
#[cfg(xv6_rust_scheduler)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_scheduler(
    start: usize,
    slots: usize,
    state: unsafe extern "C" fn(usize) -> i32,
) -> i32 {
    let selected = generated_scheduler::scheduler(start, slots, |index| {
        require(
            index >= start && index < slots,
            c"scheduler: index outside scan",
        );
        unsafe { state(index) }
    });
    match selected {
        Some(index) => {
            require(
                index >= start && index < slots,
                c"scheduler: selected index outside scan",
            );
            index as i32
        }
        None => -1,
    }
}

#[cfg(xv6_rust_sleep)]
#[no_mangle]
pub extern "C" fn xv6_rust_sleep(has_process: i32, has_lock: i32, same_lock: i32) -> i32 {
    let expected = if has_process == 0 {
        Err(1)
    } else if has_lock == 0 {
        Err(2)
    } else {
        Ok(same_lock == 0)
    };
    let result = generated_sleep::sleep(has_process != 0, has_lock != 0, same_lock != 0);
    require(result == expected, c"sleep: invalid lock exchange decision");
    match result {
        Ok(exchange) => i32::from(exchange),
        Err(error) => -error,
    }
}

#[cfg(xv6_rust_exit)]
#[no_mangle]
pub extern "C" fn xv6_rust_exit(is_child: i32, zombie: i32) -> i32 {
    let is_child = is_child != 0;
    let zombie = zombie != 0;
    let (reparent, wake) = generated_exit::exit(is_child, zombie);
    require(
        reparent == is_child && wake == (is_child && zombie),
        c"exit: pass only children to init and wake it for a zombie",
    );
    i32::from(reparent) + i32::from(wake)
}

#[cfg(xv6_rust_sys_sbrk)]
extern "C" {
    fn argint(n: i32, value: *mut i32) -> i32;
}

#[cfg(xv6_rust_sys_sbrk)]
fn first_int_arg() -> Option<i32> {
    let mut value = 0;
    // SAFETY: C reads the current syscall argument and writes this local.
    (unsafe { argint(0, &mut value) } >= 0).then_some(value)
}

/// # Safety
/// The callbacks read and resize the current syscall's process.
#[cfg(xv6_rust_sys_sbrk)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_sbrk(
    current: unsafe extern "C" fn() -> u32,
    resize: unsafe extern "C" fn(i32) -> i32,
) -> i32 {
    let delta = Cell::new(None);
    let old = Cell::new(None);
    generated_sys_sbrk::sys_sbrk(
        || {
            let value = first_int_arg();
            delta.set(value);
            value
        },
        || {
            require(
                delta.get().is_some(),
                c"sys_sbrk: read the break after fetching the delta",
            );
            let value = unsafe { current() };
            old.set(Some(value));
            value
        },
        |value| {
            require(
                delta.get() == Some(value) && old.get().is_some(),
                c"sys_sbrk: resize the requested delta after reading the old break",
            );
            unsafe { resize(value) >= 0 }
        },
    )
}

#[cfg(xv6_rust_sys_sleep)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_sleep(start: u32, now: u32, requested: i32) -> i32 {
    i32::from(generated_sys_sleep::sys_sleep(start, now, requested))
}

/// # Safety
/// C's kill callback operates on the signed PID obtained from the syscall.
#[cfg(xv6_rust_sys_kill)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_kill(kill: unsafe extern "C" fn(i32) -> i32) -> i32 {
    let requested = Cell::new(None);
    generated_sys_kill::sys_kill(
        || {
            let pid = first_int_arg();
            requested.set(pid);
            pid
        },
        |pid| {
            require(
                requested.get() == Some(pid),
                c"sys_kill: use only the fetched PID",
            );
            unsafe { kill(pid) }
        },
    )
}

#[no_mangle]
pub extern "C" fn xv6_rust_allocproc_test() {
    use generated_allocproc::allocproc;

    let failure = c"allocproc check: select the first unused slot and stop searching";
    let mut next = 0;
    let chosen = allocproc(5, |index| {
        require(index == next && index <= 2, failure);
        next += 1;
        index == 2
    });
    require(
        chosen == Some(2) && next == 3 && allocproc(3, |_| false).is_none(),
        failure,
    );
    require(
        allocproc(0, |_| {
            require(false, failure);
            false
        })
        .is_none(),
        failure,
    );
}

#[cfg(xv6_rust_fork)]
#[no_mangle]
pub extern "C" fn xv6_rust_fork_test() {
    use generated_fork::fork;

    let failure = c"fork check: allocate before copying and stop if allocation fails";
    for (allocated, copied) in [(false, false), (true, false), (true, true)] {
        let phase = Cell::new(0);
        let result = fork(
            || {
                require(phase.replace(1) == 0, failure);
                allocated
            },
            || {
                require(phase.replace(2) == 1 && allocated, failure);
                copied
            },
        );
        require(
            result == copied && phase.get() == if allocated { 2 } else { 1 },
            failure,
        );
    }
}

#[cfg(xv6_rust_wait)]
#[no_mangle]
pub extern "C" fn xv6_rust_wait_test() {
    use generated_wait::wait;

    let failure = c"wait check: reap the first exited child even when killed, else sleep only for live children";
    for (children, killed, expected, calls) in [
        ([None, Some(false), Some(true), Some(true)], true, 2, 3),
        ([None, Some(false), None, None], true, -2, 4),
        ([None, Some(false), None, None], false, -1, 4),
        ([None, None, None, None], false, -2, 4),
    ] {
        let mut next = 0;
        let result = wait(children.len(), killed, |index| {
            require(index == next && index < calls, failure);
            next += 1;
            children[index]
        });
        require(result == expected && next == calls, failure);
    }
    require(
        wait(0, false, |_| {
            require(false, failure);
            None
        }) == -2,
        failure,
    );
}

#[cfg(xv6_rust_wakeup1)]
#[no_mangle]
pub extern "C" fn xv6_rust_wakeup1_test() {
    use generated_wakeup1::wakeup1;

    let failure = c"wakeup1 check: visit every slot and immediately wake only matching sleepers";
    let next = Cell::new(0);
    let woken = Cell::new(0);
    wakeup1(
        5,
        |index| {
            require(index == next.get() && index < 5, failure);
            next.set(index + 1);
            index == 1 || index == 4
        },
        |index| {
            require(
                index < 5 && index + 1 == next.get() && (woken.get() & (1 << index)) == 0,
                failure,
            );
            woken.set(woken.get() | (1 << index));
        },
    );
    require(next.get() == 5 && woken.get() == 0b10010, failure);
}

#[cfg(xv6_rust_kill)]
#[no_mangle]
pub extern "C" fn xv6_rust_kill_test() {
    use generated_kill::kill;

    let failure = c"kill check: choose the first matching PID and preserve its sleeping state";
    let processes = [(0, false), (7, true), (7, false), (9, false)];
    for (pid, expected, calls) in [
        (0, Some((0, false)), 1),
        (7, Some((1, true)), 2),
        (9, Some((3, false)), 4),
        (-1, None, 4),
    ] {
        let mut next = 0;
        let result = kill(processes.len(), pid, |index| {
            require(index == next && index < calls, failure);
            next += 1;
            processes[index]
        });
        require(result == expected && next == calls, failure);
    }
}

#[cfg(xv6_rust_sched)]
#[no_mangle]
pub extern "C" fn xv6_rust_sched_test() {
    use generated_sched::sched;

    let failure = c"sched check: check table lock, depth, running state, then interrupts in order";
    for (held, depth, running, interrupts, expected, calls) in [
        (false, 1, false, false, 1, 0),
        (true, 0, false, false, 2, 1),
        (true, 2, false, false, 2, 1),
        (true, 1, true, true, 3, 2),
        (true, 1, false, true, 4, 3),
        (true, 1, false, false, 0, 3),
    ] {
        let phase = Cell::new(0);
        let result = sched(
            held,
            || {
                require(phase.replace(1) == 0 && held, failure);
                depth
            },
            || {
                require(phase.replace(2) == 1 && depth == 1, failure);
                running
            },
            || {
                require(phase.replace(3) == 2 && !running, failure);
                interrupts
            },
        );
        require(result == expected && phase.get() == calls, failure);
    }
}

#[cfg(xv6_rust_scheduler)]
#[no_mangle]
pub extern "C" fn xv6_rust_scheduler_test() {
    use generated_scheduler::scheduler;

    let failure = c"scheduler check: resume at start and return the first runnable slot";
    let states = [3, 4, 2, 3, 3];
    let mut next = 1;
    let selected = scheduler(1, states.len(), |index| {
        require(index == next && index <= 3, failure);
        next += 1;
        states[index]
    });
    require(
        selected == Some(3) && next == 4 && scheduler(1, 3, |_| 2).is_none(),
        failure,
    );
    require(
        scheduler(5, 5, |_| {
            require(false, failure);
            3
        })
        .is_none(),
        failure,
    );
}

#[cfg(xv6_rust_sleep)]
#[no_mangle]
pub extern "C" fn xv6_rust_sleep_test() {
    use generated_sleep::sleep;

    require(
        sleep(false, false, false) == Err(1)
            && sleep(false, true, true) == Err(1)
            && sleep(true, false, false) == Err(2)
            && sleep(true, true, true) == Ok(false)
            && sleep(true, true, false) == Ok(true),
        c"sleep check: reject missing process before lock and exchange only a different lock",
    );
}

#[cfg(xv6_rust_exit)]
#[no_mangle]
pub extern "C" fn xv6_rust_exit_test() {
    use generated_exit::exit;

    require(
        exit(false, false) == (false, false)
            && exit(false, true) == (false, false)
            && exit(true, false) == (true, false)
            && exit(true, true) == (true, true),
        c"exit check: reparent only children and wake init only for an exited child",
    );
}

#[cfg(xv6_rust_sys_sbrk)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_sbrk_test() {
    use generated_sys_sbrk::sys_sbrk;

    let failure =
        c"sys_sbrk check: fetch delta, read the old break, resize, and return the previous break";
    for (delta, old, success, expected, calls) in [
        (None, 4096, true, -1, 1),
        (Some(-1), 4096, true, 4096, 3),
        (Some(0), u32::MAX, true, -1, 3),
        (Some(0), 23, true, 23, 3),
        (Some(1), 4096, false, -1, 3),
    ] {
        let phase = Cell::new(0);
        let result = sys_sbrk(
            || {
                require(phase.replace(1) == 0, failure);
                delta
            },
            || {
                require(phase.replace(2) == 1 && delta.is_some(), failure);
                old
            },
            |value| {
                require(phase.replace(3) == 2 && delta == Some(value), failure);
                success
            },
        );
        require(result == expected && phase.get() == calls, failure);
    }
}

#[cfg(xv6_rust_sys_sleep)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_sleep_test() {
    use generated_sys_sleep::sys_sleep;

    require(
        !sys_sleep(10, 10, 0)
            && sys_sleep(10, 10, 1)
            && !sys_sleep(10, 11, 1)
            && sys_sleep(u32::MAX - 1, 1, 4)
            && !sys_sleep(u32::MAX - 1, 1, 3)
            && sys_sleep(0, 1, -1)
            && !sys_sleep(0, u32::MAX, -1),
        c"sys_sleep check: use wrapping elapsed ticks and the unsigned requested count",
    );
}

#[cfg(xv6_rust_sys_kill)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_kill_test() {
    use generated_sys_kill::sys_kill;

    let failure = c"sys_kill check: forward the exact PID and return the kill result";
    for (arg, returned, expected) in [(None, 0, -1), (Some(0), -1, -1), (Some(-7), 4, 4)] {
        let phase = Cell::new(0);
        let result = sys_kill(
            || {
                require(phase.replace(1) == 0, failure);
                arg
            },
            |pid| {
                require(phase.replace(2) == 1 && arg == Some(pid), failure);
                returned
            },
        );
        require(
            result == expected && phase.get() == if arg.is_some() { 2 } else { 1 },
            failure,
        );
    }
}
