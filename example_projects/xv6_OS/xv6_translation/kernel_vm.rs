use super::kernel_inode_io::require;

const PAGE_SIZE: u32 = 4096;
const PAGE_MASK: u32 = PAGE_SIZE - 1;
#[cfg(xv6_rust_uva2ka)]
const PTE_PRESENT: u32 = 0x001;
#[cfg(xv6_rust_clearpteu)]
const PTE_USER: u32 = 0x004;

#[path = "walkpgdir.rs"]
#[forbid(unsafe_code)]
mod generated_walkpgdir;

#[cfg(xv6_rust_mappages)]
#[path = "mappages.rs"]
#[forbid(unsafe_code)]
mod generated_mappages;

#[cfg(xv6_rust_clearpteu)]
#[path = "clearpteu.rs"]
#[forbid(unsafe_code)]
mod generated_clearpteu;

#[cfg(xv6_rust_uva2ka)]
#[path = "uva2ka.rs"]
#[forbid(unsafe_code)]
mod generated_uva2ka;

#[cfg(xv6_rust_copyout)]
#[path = "copyout.rs"]
#[forbid(unsafe_code)]
mod generated_copyout;

#[cfg(xv6_rust_loaduvm)]
#[path = "loaduvm.rs"]
#[forbid(unsafe_code)]
mod generated_loaduvm;

#[cfg(xv6_rust_allocuvm)]
#[path = "allocuvm.rs"]
#[forbid(unsafe_code)]
mod generated_allocuvm;

#[cfg(xv6_rust_deallocuvm)]
#[path = "deallocuvm.rs"]
#[forbid(unsafe_code)]
mod generated_deallocuvm;

#[cfg(xv6_rust_freevm)]
#[path = "freevm.rs"]
#[forbid(unsafe_code)]
mod generated_freevm;

#[cfg(xv6_rust_copyuvm)]
#[path = "copyuvm.rs"]
#[forbid(unsafe_code)]
mod generated_copyuvm;

#[cfg(xv6_rust_setupkvm)]
#[path = "setupkvm.rs"]
#[forbid(unsafe_code)]
mod generated_setupkvm;

#[cfg(xv6_rust_growproc)]
#[path = "growproc.rs"]
#[forbid(unsafe_code)]
mod generated_growproc;

/// # Safety
/// table_out points to writable storage owned by the C caller.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_walkpgdir(va: u32, table_out: *mut u32) -> u32 {
    let (directory, table) = generated_walkpgdir::walkpgdir(va);
    require(
        directory < 1024 && table < 1024 && (directory << 22 | table << 12) == va & !PAGE_MASK,
        c"walkpgdir: invalid page indexes",
    );
    unsafe { *table_out = table };
    directory
}

/// # Safety
/// last_out points to writable storage owned by the C caller.
#[cfg(xv6_rust_mappages)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_mappages(va: u32, size: u32, last_out: *mut u32) -> u32 {
    let (first, last) = generated_mappages::mappages(va, size);
    let end = va.wrapping_add(size).wrapping_sub(1);
    require(
        (first | last) & PAGE_MASK == 0
            && va.wrapping_sub(first) < PAGE_SIZE
            && end.wrapping_sub(last) < PAGE_SIZE,
        c"mappages: range must cover the requested first and last pages",
    );
    unsafe { *last_out = last };
    first
}

#[cfg(xv6_rust_clearpteu)]
#[no_mangle]
pub extern "C" fn xv6_rust_clearpteu(entry: u32) -> u32 {
    let updated = generated_clearpteu::clearpteu(entry);
    require(
        updated & PTE_USER == 0 && (updated | PTE_USER) == (entry | PTE_USER),
        c"clearpteu: clear only the user-access bit",
    );
    updated
}

/// # Safety
/// physical_out points to writable storage owned by the C caller.
#[cfg(xv6_rust_uva2ka)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_uva2ka(entry: u32, physical_out: *mut u32) -> i32 {
    let Some(physical) = generated_uva2ka::uva2ka(entry) else {
        return 0;
    };
    let required = PTE_PRESENT | PTE_USER;
    require(
        entry & required == required && physical == entry & !PAGE_MASK,
        c"uva2ka: expected the physical base of a present user page",
    );
    unsafe { *physical_out = physical };
    1
}

/// # Safety
/// The output pointers refer to disjoint writable storage owned by C.
#[cfg(xv6_rust_copyout)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_copyout(
    va: u32,
    remaining: u32,
    base_out: *mut u32,
    offset_out: *mut u32,
) -> u32 {
    let (base, offset, count) = generated_copyout::copyout(va, remaining);
    require(
        base & PAGE_MASK == 0
            && offset < PAGE_SIZE
            && base.checked_add(offset) == Some(va)
            && count == remaining.min(PAGE_SIZE - offset),
        c"copyout: chunk must stay inside the requested page and remaining bytes",
    );
    unsafe {
        *base_out = base;
        *offset_out = offset;
    }
    count
}

/// # Safety
/// The output pointers refer to disjoint writable storage owned by C.
#[cfg(xv6_rust_loaduvm)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_loaduvm(
    address: u32,
    size: u32,
    whole_out: *mut u32,
    tail_out: *mut u32,
) -> i32 {
    let Some((whole, tail)) = generated_loaduvm::loaduvm(address, size) else {
        return 0;
    };
    require(
        (address | whole) & PAGE_MASK == 0
            && tail < PAGE_SIZE
            && whole.checked_add(tail) == Some(size),
        c"loaduvm: invalid split between full and partial pages",
    );
    unsafe {
        *whole_out = whole;
        *tail_out = tail;
    }
    1
}

/// # Safety
/// The outputs point to disjoint writable storage owned by C.
#[cfg(xv6_rust_allocuvm)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_allocuvm(
    old: u32,
    new: u32,
    limit: u32,
    first_out: *mut u32,
    size_out: *mut u32,
) -> i32 {
    let Some((first, size)) = generated_allocuvm::allocuvm(old, new, limit) else {
        return 0;
    };
    let valid_range = if new < old {
        first == old && size == old
    } else {
        size == new && first & PAGE_MASK == 0 && first.wrapping_sub(old) < PAGE_SIZE
    };
    require(
        new < limit && valid_range,
        c"allocuvm: invalid allocation range",
    );
    unsafe {
        *first_out = first;
        *size_out = size;
    }
    1
}

#[cfg(xv6_rust_deallocuvm)]
#[no_mangle]
pub extern "C" fn xv6_rust_deallocuvm(address: u32, has_table: i32) -> u32 {
    const TABLE_SPAN: u32 = 0x0040_0000;
    let next = generated_deallocuvm::deallocuvm(address, has_table != 0);
    let advance = if has_table != 0 {
        PAGE_SIZE
    } else {
        TABLE_SPAN - (address & (TABLE_SPAN - 1))
    };
    require(
        next.wrapping_sub(address) == advance,
        c"deallocuvm: advance to the next page or table boundary",
    );
    next
}

/// # Safety
/// physical_out points to writable storage owned by C.
#[cfg(xv6_rust_freevm)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_freevm(entry: u32, physical_out: *mut u32) -> i32 {
    let physical = generated_freevm::freevm(entry);
    let expected = (entry & PTE_PRESENT != 0).then_some(entry & !PAGE_MASK);
    require(
        physical == expected,
        c"freevm: select only the present page table",
    );
    let Some(physical) = physical else {
        return 0;
    };
    unsafe { *physical_out = physical };
    1
}

/// # Safety
/// The outputs point to disjoint writable storage owned by C.
#[cfg(xv6_rust_copyuvm)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_copyuvm(
    entry: u32,
    physical_out: *mut u32,
    flags_out: *mut u32,
) -> i32 {
    let Some((physical, flags)) = generated_copyuvm::copyuvm(entry) else {
        return 0;
    };
    require(
        physical == entry & !PAGE_MASK && flags == entry & PAGE_MASK && flags & PTE_PRESENT != 0,
        c"copyuvm: preserve the address and all flags of the present page",
    );
    unsafe {
        *physical_out = physical;
        *flags_out = flags;
    }
    1
}

#[cfg(xv6_rust_setupkvm)]
extern "C" {
    fn xv6_kvm_map(directory: *mut u32, index: usize) -> i32;
}

/// # Safety
/// directory is the C caller's live, exclusively owned page directory,
/// and mappings is the number of entries in the C mapping table.
#[cfg(xv6_rust_setupkvm)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_setupkvm(directory: *mut u32, mappings: usize) -> i32 {
    let mut next = 0;
    let mut failed = false;
    let valid = generated_setupkvm::setupkvm(mappings, |index| {
        require(
            index == next && index < mappings && !failed,
            c"setupkvm: request each mapping in order and stop after failure",
        );
        next += 1;
        failed = unsafe { xv6_kvm_map(directory, index) } == 0;
        !failed
    });
    require(
        if valid {
            next == mappings && !failed
        } else {
            failed
        },
        c"setupkvm: return success only after all mappings succeed",
    );
    i32::from(valid)
}

/// # Safety
/// target_out points to writable storage owned by C.
#[cfg(xv6_rust_growproc)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_growproc(current: u32, delta: i32, target_out: *mut u32) -> i32 {
    let (direction, target) = generated_growproc::growproc(current, delta);
    require(
        direction == delta.signum() && target == current.wrapping_add(delta as u32),
        c"growproc: resize direction and target must match the requested delta",
    );
    unsafe { *target_out = target };
    direction
}

#[no_mangle]
pub extern "C" fn xv6_rust_walkpgdir_test() {
    use generated_walkpgdir::walkpgdir;

    require(
        walkpgdir(0) == (0, 0)
            && walkpgdir(0x0040_0000) == (1, 0)
            && walkpgdir((17 << 22) | (701 << 12) | 0xab4) == (17, 701)
            && walkpgdir(u32::MAX) == (1023, 1023),
        c"walkpgdir check: decode the directory and table indexes without the page offset",
    );
}

#[cfg(xv6_rust_mappages)]
#[no_mangle]
pub extern "C" fn xv6_rust_mappages_test() {
    use generated_mappages::mappages;

    require(
        mappages(0x1000, 4096) == (0x1000, 0x1000)
            && mappages(0x1003, 4094) == (0x1000, 0x2000)
            && mappages(0xfe00_0000, 0x0200_0000) == (0xfe00_0000, 0xffff_f000)
            && mappages(0xffff_f001, 4096) == (0xffff_f000, 0)
            && mappages(0, 0) == (0, 0xffff_f000),
        c"mappages check: round the first and inclusive last address with 32-bit wrapping",
    );
}

#[cfg(xv6_rust_clearpteu)]
#[no_mangle]
pub extern "C" fn xv6_rust_clearpteu_test() {
    use generated_clearpteu::clearpteu;

    require(
        clearpteu(0x1234_5087) == 0x1234_5083
            && clearpteu(0x1234_5083) == 0x1234_5083
            && clearpteu(4) == 0
            && clearpteu(u32::MAX) == u32::MAX - 4,
        c"clearpteu check: preserve every bit except user access",
    );
}

#[cfg(xv6_rust_uva2ka)]
#[no_mangle]
pub extern "C" fn xv6_rust_uva2ka_test() {
    use generated_uva2ka::uva2ka;

    require(
        uva2ka(0).is_none()
            && uva2ka(0x1234_5004).is_none()
            && uva2ka(0x1234_5001).is_none()
            && uva2ka(0x1234_5085) == Some(0x1234_5000)
            && uva2ka(0x1234_5007) == Some(0x1234_5000)
            && uva2ka(5) == Some(0),
        c"uva2ka check: return the page base only for present user pages",
    );
}

#[cfg(xv6_rust_copyout)]
#[no_mangle]
pub extern "C" fn xv6_rust_copyout_test() {
    use generated_copyout::copyout;

    require(
        copyout(0x1000, 8192) == (0x1000, 0, 4096)
            && copyout(0x1ffe, 3) == (0x1000, 4094, 2)
            && copyout(0x1234, 15) == (0x1000, 0x234, 15)
            && copyout(0x1234, 0) == (0x1000, 0x234, 0)
            && copyout(u32::MAX, 8) == (0xffff_f000, 4095, 1),
        c"copyout check: bound a copy by the request and the remainder of the current page",
    );
}

#[cfg(xv6_rust_loaduvm)]
extern "C" {
    fn cprintf(format: *const core::ffi::c_char, ...);
}

#[cfg(xv6_rust_loaduvm)]
fn print_loaduvm_result(label: &core::ffi::CStr, result: Option<(u32, u32)>) {
    // SAFETY: The formats and label are NUL-terminated. xv6's %x takes a u32.
    unsafe {
        match result {
            Some((whole, tail)) => cprintf(
                c"%s Some((0x%x, 0x%x))".as_ptr(),
                label.as_ptr(),
                whole,
                tail,
            ),
            None => cprintf(c"%s None".as_ptr(), label.as_ptr()),
        }
    }
}

#[cfg(xv6_rust_loaduvm)]
#[no_mangle]
pub extern "C" fn xv6_rust_loaduvm_test() {
    use generated_loaduvm::loaduvm;

    for (address, size, expected) in [
        (0x4001, 0, None),
        (0x4001, 4097, None),
        (0x4000, 0, Some((0, 0))),
        (0x4000, 3, Some((0, 3))),
        (0x4000, 4096, Some((4096, 0))),
        (0x4000, 4099, Some((4096, 3))),
        (0x4000, u32::MAX, Some((0xffff_f000, 4095))),
    ] {
        let actual = loaduvm(address, size);
        if actual != expected {
            // SAFETY: The format is NUL-terminated and both arguments are u32.
            unsafe { cprintf(c"loaduvm(0x%x, 0x%x): ".as_ptr(), address, size) };
            print_loaduvm_result(c"expected", expected);
            print_loaduvm_result(c", got", actual);
            unsafe { cprintf(c"\n".as_ptr()) };
            require(false, c"loaduvm check: incorrect alignment or byte counts");
        }
    }
}

#[cfg(xv6_rust_allocuvm)]
#[no_mangle]
pub extern "C" fn xv6_rust_allocuvm_test() {
    use generated_allocuvm::allocuvm;

    require(
        allocuvm(0, 0x8000_0000, 0x8000_0000).is_none()
            && allocuvm(0x9000_0000, 0x8000_0000, 0x8000_0000).is_none(),
        c"allocuvm check: reject reaching the kernel limit before checking for shrink",
    );
    require(
        allocuvm(4097, 4096, 0x8000_0000) == Some((4097, 4097))
            && allocuvm(4096, 4096, 0x8000_0000) == Some((4096, 4096))
            && allocuvm(4097, 5000, 0x8000_0000) == Some((8192, 5000))
            && allocuvm(4097, 8193, 0x8000_0000) == Some((8192, 8193)),
        c"allocuvm check: preserve the size on shrink and round the first growth page up",
    );
}

#[cfg(xv6_rust_deallocuvm)]
#[no_mangle]
pub extern "C" fn xv6_rust_deallocuvm_test() {
    use generated_deallocuvm::deallocuvm;

    require(
        deallocuvm(0x2000, true) == 0x3000
            && deallocuvm(0x2000, false) == 0x0040_0000
            && deallocuvm(0x0040_1000, false) == 0x0080_0000
            && deallocuvm(0xffff_f000, true) == 0
            && deallocuvm(0xffc0_1000, false) == 0,
        c"deallocuvm check: skip absent 4 MiB tables or advance one page with 32-bit wrapping",
    );
}

#[cfg(xv6_rust_freevm)]
#[no_mangle]
pub extern "C" fn xv6_rust_freevm_test() {
    use generated_freevm::freevm;

    require(
        freevm(0x1234_5006).is_none()
            && freevm(0x1234_5081) == Some(0x1234_5000)
            && freevm(0xffff_ffff) == Some(0xffff_f000)
            && freevm(1) == Some(0),
        c"freevm check: use presence alone and strip all flags from the table address",
    );
}

#[cfg(xv6_rust_copyuvm)]
#[no_mangle]
pub extern "C" fn xv6_rust_copyuvm_test() {
    use generated_copyuvm::copyuvm;

    require(
        copyuvm(0x1234_5006).is_none()
            && copyuvm(0x1234_5083) == Some((0x1234_5000, 0x083))
            && copyuvm(0x1234_5ff7) == Some((0x1234_5000, 0xff7))
            && copyuvm(1) == Some((0, 1)),
        c"copyuvm check: reject absent pages and preserve every flag including clear user access",
    );
}

#[cfg(xv6_rust_setupkvm)]
#[no_mangle]
pub extern "C" fn xv6_rust_setupkvm_test() {
    use generated_setupkvm::setupkvm;

    let failure = c"setupkvm check: call each mapping in order and stop immediately on false";
    require(
        setupkvm(0, |_| {
            require(false, failure);
            false
        }),
        failure,
    );
    for failure_at in [0, 2, 4] {
        let mut next = 0;
        let mapped = setupkvm(4, |index| {
            require(index == next && index <= failure_at, failure);
            next += 1;
            index != failure_at
        });
        require(
            mapped == (failure_at == 4) && next == (failure_at + 1).min(4),
            failure,
        );
    }
}

#[cfg(xv6_rust_growproc)]
#[no_mangle]
pub extern "C" fn xv6_rust_growproc_test() {
    use generated_growproc::growproc;

    require(
        growproc(4096, 1) == (1, 4097)
            && growproc(4096, -1) == (-1, 4095)
            && growproc(4096, 0) == (0, 4096)
            && growproc(0, -1) == (-1, u32::MAX)
            && growproc(u32::MAX, 1) == (1, 0),
        c"growproc check: select growth, shrink, or unchanged with a wrapping target size",
    );
}
