use core::ffi::c_char;
use core::ptr::{self, NonNull};

use super::kernel_inode_io::require;

#[path = "kalloc.rs"]
#[forbid(unsafe_code)]
mod generated_kalloc;

#[cfg(xv6_rust_kfree)]
#[path = "kfree.rs"]
#[forbid(unsafe_code)]
mod generated_kfree;

#[cfg(xv6_rust_freerange)]
#[path = "freerange.rs"]
#[forbid(unsafe_code)]
mod generated_freerange;

#[repr(C)]
pub struct FreePage {
    next: *mut FreePage,
}

/// # Safety
/// head points to the live C free-list head. The caller has exclusive access
/// to the list, through the allocator lock or during single-CPU bootstrap.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_kalloc(head: *mut *mut FreePage) -> *mut c_char {
    let first = NonNull::new(unsafe { *head });
    let mut successor = None;
    let result = generated_kalloc::kalloc(first, |page| {
        require(
            first == Some(page),
            c"kalloc: requested link of a different page",
        );
        let next = NonNull::new(unsafe { page.as_ref() }.next);
        successor = Some(next);
        next
    });
    let Some((page, next)) = result else {
        require(first.is_none(), c"kalloc: discarded a free page");
        return ptr::null_mut();
    };
    require(
        first == Some(page) && successor == Some(next),
        c"kalloc: returned an invalid free-list update",
    );
    unsafe { *head = next.map_or(ptr::null_mut(), NonNull::as_ptr) };
    page.as_ptr().cast()
}

#[cfg(xv6_rust_kfree)]
#[no_mangle]
pub extern "C" fn xv6_rust_kfree(
    address: u32,
    kernel_end: u32,
    kernel_base: u32,
    physical_top: u32,
    page_size: u32,
) -> i32 {
    i32::from(generated_kfree::kfree(
        address,
        kernel_end,
        kernel_base,
        physical_top,
        page_size,
    ))
}

/// # Safety
/// first_out points to the C caller's exclusive output for the first page.
#[cfg(xv6_rust_freerange)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_freerange(
    start: u32,
    end: u32,
    page_size: u32,
    first_out: *mut u32,
) -> u32 {
    let Some((first, count)) = generated_freerange::freerange(start, end, page_size) else {
        return 0;
    };
    require(
        first >= start
            && first - start < page_size
            && first % page_size == 0
            && count != 0
            && end
                .checked_sub(first)
                .is_some_and(|bytes| count == bytes / page_size),
        c"freerange: invalid aligned page range",
    );
    unsafe { *first_out = first };
    count
}

#[no_mangle]
pub extern "C" fn xv6_rust_kalloc_test() {
    use generated_kalloc::kalloc;

    let failure = c"kalloc check: return the head and read its successor only for a nonempty list";
    require(
        kalloc(None::<u32>, |_| {
            require(false, failure);
            None
        })
        .is_none(),
        failure,
    );
    for successor in [Some(9), None] {
        let mut read_link = false;
        let result = kalloc(Some(7), |head| {
            require(head == 7, failure);
            read_link = true;
            successor
        });
        require(read_link && result == Some((7, successor)), failure);
    }
}

#[cfg(xv6_rust_kfree)]
#[no_mangle]
pub extern "C" fn xv6_rust_kfree_test() {
    use generated_kfree::kfree;

    let base = 0x8000_0000;
    let end = base + 0x4001;
    let top = 0x10_0000;
    let size = 0x1000;
    require(
        !kfree(base + 0x4000, end, base, top, size)
            && kfree(base + 0x5000, end, base, top, size)
            && !kfree(base + 0x5001, end, base, top, size)
            && kfree(base + top - size, end, base, top, size)
            && !kfree(base + top, end, base, top, size)
            && !kfree(size, 0, base, top, size)
            && kfree(base + 0x20, base + 0x20, base, top, 0x10),
        c"kfree check: require an aligned page at or after the kernel end and strictly below physical top",
    );
}

#[cfg(xv6_rust_freerange)]
#[no_mangle]
pub extern "C" fn xv6_rust_freerange_test() {
    use generated_freerange::freerange;

    require(
        freerange(0x1000, 0x3000, 0x1000) == Some((0x1000, 2))
            && freerange(0x1001, 0x3001, 0x1000) == Some((0x2000, 1))
            && freerange(0x1001, 0x2fff, 0x1000).is_none()
            && freerange(0x4000, 0x3000, 0x1000).is_none()
            && freerange(9, 41, 8) == Some((16, 3))
            && freerange(u32::MAX - 1, u32::MAX, 4).is_none(),
        c"freerange check: round the start up and include only whole pages below the exclusive end",
    );
}
