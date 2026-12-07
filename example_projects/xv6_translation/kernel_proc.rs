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
