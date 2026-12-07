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
