use core::cell::Cell;
#[cfg(xv6_rust_seginit)]
use core::ffi::c_void;

use super::kernel_inode_io::require;

#[path = "mycpu.rs"]
#[forbid(unsafe_code)]
mod generated_mycpu;

#[cfg(xv6_rust_seginit)]
#[path = "seginit.rs"]
#[forbid(unsafe_code)]
mod generated_seginit;

#[cfg(xv6_rust_kvmalloc)]
#[path = "kvmalloc.rs"]
#[forbid(unsafe_code)]
mod generated_kvmalloc;

#[cfg(xv6_rust_switchkvm)]
#[path = "switchkvm.rs"]
#[forbid(unsafe_code)]
mod generated_switchkvm;

#[cfg(xv6_rust_switchuvm)]
#[path = "switchuvm.rs"]
#[forbid(unsafe_code)]
mod generated_switchuvm;

#[cfg(xv6_rust_inituvm)]
#[path = "inituvm.rs"]
#[forbid(unsafe_code)]
mod generated_inituvm;

#[cfg(xv6_rust_userinit)]
#[path = "userinit.rs"]
#[forbid(unsafe_code)]
mod generated_userinit;

#[cfg(xv6_rust_forkret)]
#[path = "forkret.rs"]
#[forbid(unsafe_code)]
mod generated_forkret;

#[cfg(xv6_rust_tvinit)]
#[path = "tvinit.rs"]
#[forbid(unsafe_code)]
mod generated_tvinit;

#[cfg(xv6_rust_trap)]
#[path = "trap.rs"]
#[forbid(unsafe_code)]
mod generated_trap;

/// # Safety
/// C calls this with interrupts disabled and can read APIC IDs below count.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_mycpu(
    apic_id: i32,
    count: usize,
    cpu_apic: unsafe extern "C" fn(usize) -> u8,
) -> i32 {
    let selected = generated_mycpu::mycpu(apic_id, count, |index| {
        require(index < count, c"mycpu: read outside the CPU array");
        unsafe { cpu_apic(index) }
    });
    selected.map_or(-1, |index| {
        require(
            index < count,
            c"mycpu: selected index outside the CPU array",
        );
        index as i32
    })
}

/// # Safety
/// C writes the supplied entry in the current CPU's GDT.
#[cfg(xv6_rust_seginit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_seginit(
    cpu: *mut c_void,
    write: unsafe extern "C" fn(*mut c_void, usize, u8, u8),
) {
    generated_seginit::seginit(|index, kind, privilege| {
        require(
            (1..=4).contains(&index),
            c"seginit: invalid flat segment index",
        );
        unsafe { write(cpu, index, kind, privilege) };
    });
}

/// # Safety
/// C allocates, installs, and activates its kernel page directory.
#[cfg(xv6_rust_kvmalloc)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_kvmalloc(
    allocate: unsafe extern "C" fn() -> *mut u32,
    install: unsafe extern "C" fn(*mut u32),
    activate: unsafe extern "C" fn(),
) {
    generated_kvmalloc::kvmalloc(
        || unsafe { allocate() },
        |directory| unsafe { install(directory) },
        || unsafe { activate() },
    );
}

#[cfg(xv6_rust_switchkvm)]
#[no_mangle]
pub extern "C" fn xv6_rust_switchkvm(virtual_address: u32, kernel_base: u32) -> u32 {
    generated_switchkvm::switchkvm(virtual_address, kernel_base)
}

/// # Safety
/// C supplies writable scalar outputs and uses them only on success.
#[cfg(xv6_rust_switchuvm)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_switchuvm(
    has_process: i32,
    kernel_stack: u32,
    page_directory: u32,
    stack_size: u32,
    kernel_base: u32,
    stacktop: *mut u32,
    physical_directory: *mut u32,
) -> i32 {
    match generated_switchuvm::switchuvm(
        has_process != 0,
        kernel_stack,
        page_directory,
        stack_size,
        kernel_base,
    ) {
        Ok((stack, directory)) => {
            unsafe {
                *stacktop = stack;
                *physical_directory = directory;
            }
            0
        }
        Err(reason) => {
            require((1..=3).contains(&reason), c"switchuvm: unknown error code");
            reason
        }
    }
}

/// # Safety
/// The C callbacks initialize a fresh page and map it in the page directory.
/// source points to size bytes of machine init code.
#[cfg(xv6_rust_inituvm)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_inituvm(
    size: u32,
    page_directory: *mut u32,
    source: *mut core::ffi::c_char,
    allocate: unsafe extern "C" fn() -> *mut core::ffi::c_char,
    clear: unsafe extern "C" fn(*mut core::ffi::c_char),
    map: unsafe extern "C" fn(*mut u32, *mut core::ffi::c_char),
    copy: unsafe extern "C" fn(*mut core::ffi::c_char, *mut core::ffi::c_char, u32),
) -> i32 {
    i32::from(generated_inituvm::inituvm(
        size,
        || unsafe { allocate() },
        |page| unsafe { clear(page) },
        |page| unsafe { map(page_directory, page) },
        |page, length| {
            require(
                length == size && length < 4096,
                c"inituvm: copy exactly the initial image",
            );
            unsafe { copy(page, source, length) };
        },
    ))
}

/// # Safety
/// C passes space for the five trap-frame values.
#[cfg(xv6_rust_userinit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_userinit(
    page_size: u32,
    user_code: u16,
    user_data: u16,
    privilege: u16,
    interrupts: u32,
    output: *mut [u32; 5],
) {
    let (cs, ds, flags, sp, ip) =
        generated_userinit::userinit(page_size, user_code, user_data, privilege, interrupts);
    unsafe { *output = [u32::from(cs), u32::from(ds), flags, sp, ip] };
}

/// # Safety
/// C holds the process-table lock and supplies the filesystem initializers.
#[cfg(xv6_rust_forkret)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_forkret(
    unlock: unsafe extern "C" fn(),
    first: unsafe extern "C" fn() -> i32,
    init_inodes: unsafe extern "C" fn(i32),
    init_log: unsafe extern "C" fn(i32),
    device: i32,
) {
    generated_forkret::forkret(
        || unsafe { unlock() },
        || unsafe { first() != 0 },
        || unsafe { init_inodes(device) },
        || unsafe { init_log(device) },
    );
}

/// # Safety
/// C supplies a callback to write indexes below vectors.
#[cfg(xv6_rust_tvinit)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_tvinit(
    vectors: usize,
    syscall: usize,
    write: unsafe extern "C" fn(usize, i32, u8),
) {
    generated_tvinit::tvinit(vectors, syscall, |index, trap_gate, privilege| {
        require(index < vectors, c"tvinit: gate index outside the IDT");
        unsafe { write(index, i32::from(trap_gate), privilege) };
    });
}

/// # Safety
/// These C callbacks read the current process, exit it, or yield it.
#[cfg(xv6_rust_trap)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_trap(
    user: i32,
    timer: i32,
    state: unsafe extern "C" fn() -> i32,
    terminate: unsafe extern "C" fn(),
    give_up: unsafe extern "C" fn(),
) {
    generated_trap::trap(
        user != 0,
        timer != 0,
        || {
            let flags = unsafe { state() };
            (flags >= 0).then_some((flags & 1 != 0, flags & 2 != 0))
        },
        || unsafe { terminate() },
        || unsafe { give_up() },
    );
}

#[no_mangle]
pub extern "C" fn xv6_rust_mycpu_test() {
    let failure = c"mycpu check: scan sparse APIC IDs in order and stop at the first match";
    let ids = [9, 245, 1, 245];
    for (apic_id, count, expected, reads) in [
        (245, 4, Some(1), 2),
        (1, 4, Some(2), 3),
        (9, 1, Some(0), 1),
        (9, 0, None, 0),
        (254, 4, None, 4),
        (-11, 4, None, 4),
    ] {
        let mut next = 0;
        let actual = generated_mycpu::mycpu(apic_id, count, |index| {
            require(index == next && index < reads, failure);
            next += 1;
            ids[index]
        });
        require(actual == expected && next == reads, failure);
    }
}

#[cfg(xv6_rust_seginit)]
#[no_mangle]
pub extern "C" fn xv6_rust_seginit_test() {
    let failure = c"seginit check: emit kernel and user code and data descriptors in order";
    let expected = [(1, 0x0a, 0), (2, 0x02, 0), (3, 0x0a, 3), (4, 0x02, 3)];
    let mut next = 0;
    generated_seginit::seginit(|index, kind, privilege| {
        require(
            expected.get(next) == Some(&(index, kind, privilege)),
            failure,
        );
        next += 1;
    });
    require(next == expected.len(), failure);
}

#[cfg(xv6_rust_kvmalloc)]
#[no_mangle]
pub extern "C" fn xv6_rust_kvmalloc_test() {
    let failure = c"kvmalloc check: allocate, install the unchanged value, then activate";
    for expected in [None, Some(27)] {
        let phase = Cell::new(0);
        generated_kvmalloc::kvmalloc(
            || {
                require(phase.replace(1) == 0, failure);
                expected
            },
            |value| require(phase.replace(2) == 1 && value == expected, failure),
            || require(phase.replace(3) == 2, failure),
        );
        require(phase.get() == 3, failure);
    }
}

#[cfg(xv6_rust_switchkvm)]
#[no_mangle]
pub extern "C" fn xv6_rust_switchkvm_test() {
    let failure = c"switchkvm check: subtract the supplied kernel base with wrapping";
    for (address, base, expected) in [
        (0x8000_a000, 0x8000_0000, 0xa000),
        (0x8000_0001, 0x8000_0000, 1),
        (0x8000_0000, 0x8000_0000, 0),
        (0x1000, 0xc000_0000, 0x4000_1000),
        (0x9000, 0, 0x9000),
    ] {
        require(
            generated_switchkvm::switchkvm(address, base) == expected,
            failure,
        );
    }
}

#[cfg(xv6_rust_switchuvm)]
#[no_mangle]
pub extern "C" fn xv6_rust_switchuvm_test() {
    let failure = c"switchuvm check: reject missing process, stack, or pgdir in order; return stack top and physical pgdir";
    for (has_process, stack, pgdir, size, base, expected) in [
        (false, 0, 0, 4096, 0x8000_0000, Err(1)),
        (false, 1, 2, 4096, 0x8000_0000, Err(1)),
        (true, 0, 0, 4096, 0x8000_0000, Err(2)),
        (true, 0x2000, 0, 4096, 0x8000_0000, Err(3)),
        (
            true,
            0x8000_a000,
            0x8000_4000,
            4096,
            0x8000_0000,
            Ok((0x8000_b000, 0x4000)),
        ),
        (true, u32::MAX - 1, 1, 3, 0xc000_0000, Ok((1, 0x4000_0001))),
    ] {
        require(
            generated_switchuvm::switchuvm(has_process, stack, pgdir, size, base) == expected,
            failure,
        );
    }
}

#[cfg(xv6_rust_inituvm)]
#[no_mangle]
pub extern "C" fn xv6_rust_inituvm_test() {
    let failure =
        c"inituvm check: reject images of a page or more; otherwise allocate, clear, map, and copy";
    for (size, accepted) in [
        (0, true),
        (17, true),
        (4095, true),
        (4096, false),
        (u32::MAX, false),
    ] {
        let phase = Cell::new(0);
        let actual = generated_inituvm::inituvm(
            size,
            || {
                require(accepted && phase.replace(1) == 0, failure);
                57
            },
            |page| require(page == 57 && phase.replace(2) == 1, failure),
            |page| require(page == 57 && phase.replace(3) == 2, failure),
            |page, length| {
                require(
                    page == 57 && length == size && phase.replace(4) == 3,
                    failure,
                )
            },
        );
        require(
            actual == accepted && phase.get() == if accepted { 4 } else { 0 },
            failure,
        );
    }
}

#[cfg(xv6_rust_userinit)]
#[no_mangle]
pub extern "C" fn xv6_rust_userinit_test() {
    let failure =
        c"userinit check: encode selectors, copy flags and stack pointer, and start at zero";
    for (size, code, data, privilege, flags, expected) in [
        (4096, 3, 4, 3, 0x200, (27, 35, 0x200, 4096, 0)),
        (8192, 2, 7, 1, 0x402, (17, 57, 0x402, 8192, 0)),
    ] {
        require(
            generated_userinit::userinit(size, code, data, privilege, flags) == expected,
            failure,
        );
    }
}

#[cfg(xv6_rust_forkret)]
#[no_mangle]
pub extern "C" fn xv6_rust_forkret_test() {
    let failure =
        c"forkret check: unlock first and initialize inodes then the log only on the first run";
    for first in [false, true] {
        let phase = Cell::new(0);
        generated_forkret::forkret(
            || require(phase.replace(1) == 0, failure),
            || {
                require(phase.replace(2) == 1, failure);
                first
            },
            || require(first && phase.replace(3) == 2, failure),
            || require(first && phase.replace(4) == 3, failure),
        );
        require(phase.get() == if first { 4 } else { 2 }, failure);
    }
}

#[cfg(xv6_rust_tvinit)]
#[no_mangle]
pub extern "C" fn xv6_rust_tvinit_test() {
    let failure =
        c"tvinit check: write every kernel interrupt gate, then overwrite the syscall gate";
    for (vectors, syscall, expected) in [
        (0, 0, &[][..]),
        (1, 1, &[(0, false, 0)][..]),
        (1, 0, &[(0, false, 0), (0, true, 3)][..]),
        (
            3,
            1,
            &[(0, false, 0), (1, false, 0), (2, false, 0), (1, true, 3)][..],
        ),
    ] {
        let mut next = 0;
        generated_tvinit::tvinit(vectors, syscall, |index, is_trap, privilege| {
            require(
                expected.get(next) == Some(&(index, is_trap, privilege)),
                failure,
            );
            next += 1;
        });
        require(next == expected.len(), failure);
    }
}

#[cfg(xv6_rust_trap)]
#[no_mangle]
pub extern "C" fn xv6_rust_trap_test() {
    extern "C" {
        fn cprintf(format: *const core::ffi::c_char, ...);
    }

    let failure = c"trap check: wrong state, terminate, or give_up callback order";
    let killed = Some((true, true));
    let running = Some((false, true));
    let sleeping = Some((false, false));
    let event_names = [c"state", c"terminate", c"give_up"];
    for (case, user, timer, states, events) in [
        (
            c"user already killed",
            true,
            true,
            [killed, running, running],
            &[0, 1][..],
        ),
        (
            c"user killed during yield",
            true,
            true,
            [running, running, killed],
            &[0, 0, 2, 0, 1][..],
        ),
        (
            c"kernel-mode timer",
            false,
            true,
            [killed, running, killed],
            &[0, 0, 2, 0][..],
        ),
        (
            c"running becomes sleeping",
            true,
            true,
            [running, sleeping, running],
            &[0, 0, 0][..],
        ),
        (
            c"sleeping becomes running",
            true,
            true,
            [sleeping, running, running],
            &[0, 0, 2, 0][..],
        ),
        (
            c"non-timer user trap",
            true,
            false,
            [running, running, killed],
            &[0, 0, 0, 1][..],
        ),
        (
            c"non-timer kernel trap",
            false,
            false,
            [killed, running, killed],
            &[0, 0, 0][..],
        ),
        (
            c"no process",
            true,
            true,
            [None, None, None],
            &[0, 0, 0][..],
        ),
    ] {
        let next_event = Cell::new(0);
        let event = |code: Option<usize>| {
            let index = next_event.get();
            let expected = events.get(index).copied();
            if expected != code {
                let name = |event: Option<usize>| event.map_or(c"return", |id| event_names[id]);
                // SAFETY: All strings are NUL-terminated, and %d takes an i32.
                unsafe {
                    cprintf(
                        c"trap %s, callback %d: expected %s, got %s\n".as_ptr(),
                        case.as_ptr(),
                        index as i32 + 1,
                        name(expected).as_ptr(),
                        name(code).as_ptr(),
                    );
                }
                require(false, failure);
            }
            next_event.set(index + 1);
        };
        let mut next_state = 0;
        generated_trap::trap(
            user,
            timer,
            || {
                event(Some(0));
                let state = states[next_state];
                next_state += 1;
                state
            },
            || event(Some(1)),
            || event(Some(2)),
        );
        event(None);
    }
}
