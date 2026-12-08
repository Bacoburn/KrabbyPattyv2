#[cfg(xv6_rust_memcpy)]
use core::cell::Cell;
#[cfg(xv6_rust_memcpy)]
use core::ffi::c_void;

use super::kernel_inode_io::require;

#[path = "memset.rs"]
#[forbid(unsafe_code)]
mod generated_memset;

#[cfg(xv6_rust_memmove)]
#[path = "memmove.rs"]
#[forbid(unsafe_code)]
mod generated_memmove;

#[cfg(xv6_rust_memcpy)]
#[path = "memcpy.rs"]
#[forbid(unsafe_code)]
mod generated_memcpy;

#[cfg(xv6_rust_strlen)]
#[path = "strlen.rs"]
#[forbid(unsafe_code)]
mod generated_strlen;

#[cfg(xv6_rust_memcmp)]
#[path = "memcmp.rs"]
#[forbid(unsafe_code)]
mod generated_memcmp;

#[cfg(xv6_rust_strncmp)]
#[path = "strncmp.rs"]
#[forbid(unsafe_code)]
mod generated_strncmp;

#[cfg(xv6_rust_strncpy)]
#[path = "strncpy.rs"]
#[forbid(unsafe_code)]
mod generated_strncpy;

#[cfg(xv6_rust_safestrcpy)]
#[path = "safestrcpy.rs"]
#[forbid(unsafe_code)]
mod generated_safestrcpy;

#[cfg(xv6_rust_sys_exec)]
#[path = "sys_exec.rs"]
#[forbid(unsafe_code)]
mod generated_sys_exec;

#[cfg(xv6_rust_exec)]
#[path = "exec.rs"]
#[forbid(unsafe_code)]
mod generated_exec;

/// # Safety
/// C supplies writable pointers for the fill word and word count.
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_memset(
    address: usize,
    value: i32,
    count: usize,
    word: *mut u32,
    words: *mut usize,
) -> i32 {
    let Some((pattern, length)) = generated_memset::memset(address, value, count) else {
        return 0;
    };
    require(
        address % 4 == 0 && count % 4 == 0 && length == count / 4,
        c"memset: word fill must cover exactly the aligned range",
    );
    unsafe {
        *word = pattern;
        *words = length;
    }
    1
}

#[cfg(xv6_rust_memmove)]
#[no_mangle]
pub extern "C" fn xv6_rust_memmove(destination: usize, source: usize, count: usize) -> i32 {
    i32::from(generated_memmove::memmove(destination, source, count))
}

/// # Safety
/// The C callback accepts the original source and destination ranges,
/// which may overlap.
#[cfg(xv6_rust_memcpy)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_memcpy(
    destination: *mut c_void,
    source: *const c_void,
    count: usize,
    move_bytes: unsafe extern "C" fn(*mut c_void, *const c_void, usize) -> *mut c_void,
) -> *mut c_void {
    let from = source.cast_mut();
    generated_memcpy::memcpy(destination, from, count, |to, start, length| {
        require(
            to == destination && start == from && length == count,
            c"memcpy: forward the original destination, source, and count",
        );
        unsafe { move_bytes(to, start, length) }
    })
}

#[cfg(xv6_rust_strlen)]
type ReadByte = unsafe extern "C" fn(*const c_void, usize) -> u8;
#[cfg(xv6_rust_strncpy)]
type WriteByte = unsafe extern "C" fn(*mut c_void, usize, u8);

/// # Safety
/// C's read callback reads a NUL-terminated string.
#[cfg(xv6_rust_strlen)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_strlen(text: *const c_void, read: ReadByte) -> usize {
    generated_strlen::strlen(|index| unsafe { read(text, index) })
}

/// # Safety
/// C's callback can read both count-byte ranges.
#[cfg(xv6_rust_memcmp)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_memcmp(
    left: *const c_void,
    right: *const c_void,
    count: usize,
    read: ReadByte,
) -> i32 {
    generated_memcmp::memcmp(count, |index| {
        require(index < count, c"memcmp: read outside the compared ranges");
        unsafe { (read(left, index), read(right, index)) }
    })
}

/// # Safety
/// C's callback can read each range up to and including its first NUL,
/// or count bytes when the range contains no NUL.
#[cfg(xv6_rust_strncmp)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_strncmp(
    left: *const c_void,
    right: *const c_void,
    count: usize,
    read: ReadByte,
) -> i32 {
    generated_strncmp::strncmp(count, |index| {
        require(index < count, c"strncmp: read outside the compared ranges");
        unsafe { (read(left, index), read(right, index)) }
    })
}

/// # Safety
/// C's source callback reads up to the first NUL or count bytes and the
/// destination callback can write the entire destination range.
#[cfg(xv6_rust_strncpy)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_strncpy(
    dest: *mut c_void,
    src: *const c_void,
    count: i32,
    read: ReadByte,
    write: WriteByte,
) {
    let length = count.max(0) as usize;
    generated_strncpy::strncpy(
        count,
        |index| {
            require(index < length, c"strncpy: read outside source limit");
            unsafe { read(src, index) }
        },
        |index, byte| {
            require(index < length, c"strncpy: write outside destination");
            unsafe { write(dest, index, byte) }
        },
    );
}

/// # Safety
/// C's source callback reads up to the first NUL or count minus one bytes
/// and the destination callback can write count bytes.
#[cfg(xv6_rust_safestrcpy)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_safestrcpy(
    dest: *mut c_void,
    src: *const c_void,
    count: i32,
    read: ReadByte,
    write: WriteByte,
) {
    let length = count.max(0) as usize;
    generated_safestrcpy::safestrcpy(
        count,
        |index| {
            require(
                index < length.saturating_sub(1),
                c"safestrcpy: reserve the last byte for NUL",
            );
            unsafe { read(src, index) }
        },
        |index, byte| {
            require(index < length, c"safestrcpy: write outside destination");
            unsafe { write(dest, index, byte) }
        },
    );
}

/// # Safety
/// fetch validates user word reads. store writes only within the C array
/// of slots entries described by context.
#[cfg(xv6_rust_sys_exec)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_exec(
    base: u32,
    slots: usize,
    context: *mut c_void,
    fetch: unsafe extern "C" fn(u32, *mut u32) -> i32,
    store: unsafe extern "C" fn(*mut c_void, usize, u32) -> i32,
) -> i32 {
    i32::from(generated_sys_exec::sys_exec(
        base,
        slots,
        |address| {
            let mut word = 0;
            (unsafe { fetch(address, &mut word) } >= 0).then_some(word)
        },
        |index, value| {
            require(index < slots, c"sys_exec: write outside argv");
            unsafe { store(context, index, value) != 0 }
        },
    ))
}

/// # Safety
/// C supplies a writable end pointer and uses it only if a segment loads.
#[cfg(xv6_rust_exec)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_exec(
    kind: u32,
    address: u32,
    memory: u32,
    file: u32,
    end: *mut u32,
) -> i32 {
    match generated_exec::exec(kind, address, memory, file) {
        Err(()) => -1,
        Ok(None) => 0,
        Ok(Some(limit)) => {
            unsafe { *end = limit };
            1
        }
    }
}

#[no_mangle]
pub extern "C" fn xv6_rust_memset_test() {
    let failure = c"memset check: aligned word fill repeats the low byte and covers count exactly";
    for (address, byte, count, expected) in [
        (0, 0xff1, 12, Some((0xf1f1_f1f1, 3))),
        (8, -1, 4, Some((u32::MAX, 1))),
        (4, 0x130, 0, Some((0x3030_3030, 0))),
        (5, -1, 8, None),
        (0, -1, 7, None),
        (1, 0, 0, None),
    ] {
        require(
            generated_memset::memset(address, byte, count) == expected,
            failure,
        );
    }
}

#[cfg(xv6_rust_memmove)]
#[no_mangle]
pub extern "C" fn xv6_rust_memmove_test() {
    let failure = c"memmove check: only overlap above the source requires a backward copy";
    for (destination, source, count, expected) in [
        (1, 0, 0, false),
        (4, 4, 5, false),
        (8, 10, 4, false),
        (10, 8, 4, true),
        (11, 8, 4, true),
        (12, 8, 4, false),
        (13, 8, 4, false),
        (usize::MAX, usize::MAX - 1, 3, true),
    ] {
        require(
            generated_memmove::memmove(destination, source, count) == expected,
            failure,
        );
    }
}

#[cfg(xv6_rust_memcpy)]
#[no_mangle]
pub extern "C" fn xv6_rust_memcpy_test() {
    let failure = c"memcpy check: forward all arguments once and return the memmove result";
    for len in [0, 6] {
        let called = Cell::new(false);
        let result = generated_memcpy::memcpy(17, 19, len, |to, from, count| {
            require((to, from, count) == (17, 19, len), failure);
            called.set(true);
            27
        });
        require(called.get() && result == 27, failure);
    }
}

#[cfg(xv6_rust_strlen)]
#[no_mangle]
pub extern "C" fn xv6_rust_strlen_test() {
    let failure = c"strlen check: return the first NUL offset and stop reading there";
    for bytes in [&b"\0"[..], &b"\xffa\0"[..], &b"a\0x"[..]] {
        let mut next = 0;
        let length = generated_strlen::strlen(|index| {
            require(index == next && index < bytes.len(), failure);
            next += 1;
            bytes[index]
        });
        require(bytes.get(length) == Some(&0) && next == length + 1, failure);
    }
}

#[cfg(xv6_rust_memcmp)]
#[no_mangle]
pub extern "C" fn xv6_rust_memcmp_test() {
    let failure = c"memcmp check: compare unsigned bytes through NUL and return exact difference";
    for (count, expected, pairs) in [
        (0, 0, &[][..]),
        (1, 0, &[(3, 3)][..]),
        (3, 254, &[(0, 0), (255, 1)][..]),
        (3, -127, &[(1, 128)][..]),
    ] {
        let mut next = 0;
        let result = generated_memcmp::memcmp(count, |index| {
            require(index == next && index < pairs.len(), failure);
            next += 1;
            pairs[index]
        });
        require(result == expected && next == pairs.len(), failure);
    }
}

#[cfg(xv6_rust_strncmp)]
#[no_mangle]
pub extern "C" fn xv6_rust_strncmp_test() {
    let failure = c"strncmp check: stop at a matching NUL or return the exact unsigned difference";
    for (count, expected, pairs) in [
        (0, 0, &[][..]),
        (1, 0, &[(255, 255)][..]),
        (3, 0, &[(2, 2), (0, 0)][..]),
        (3, -127, &[(1, 128)][..]),
        (3, 255, &[(1, 1), (255, 0)][..]),
        (3, -200, &[(0, 200)][..]),
    ] {
        let mut next = 0;
        let result = generated_strncmp::strncmp(count, |index| {
            require(index == next && index < pairs.len(), failure);
            next += 1;
            pairs[index]
        });
        require(result == expected && next == pairs.len(), failure);
    }
}

#[cfg(xv6_rust_strncpy)]
#[no_mangle]
pub extern "C" fn xv6_rust_strncpy_test() {
    let failure = c"strncpy check: copy in order and zero-fill only after the first NUL";
    for (count, source, expected) in [
        (-2, &b""[..], &b""[..]),
        (0, &b""[..], &b""[..]),
        (2, &b"\xffb"[..], &b"\xffb"[..]),
        (4, &b"a\0"[..], &b"a\0\0\0"[..]),
        (4, &b"\0"[..], &b"\0\0\0\0"[..]),
    ] {
        let reads = Cell::new(0);
        let writes = Cell::new(0);
        generated_strncpy::strncpy(
            count,
            |index| {
                require(
                    index == reads.get() && index == writes.get() && index < source.len(),
                    failure,
                );
                reads.set(index + 1);
                source[index]
            },
            |index, byte| {
                require(
                    index == writes.get() && expected.get(index) == Some(&byte),
                    failure,
                );
                require(reads.get() == (index + 1).min(source.len()), failure);
                writes.set(index + 1);
            },
        );
        require(
            reads.get() == source.len() && writes.get() == expected.len(),
            failure,
        );
    }
}

#[cfg(xv6_rust_safestrcpy)]
#[no_mangle]
pub extern "C" fn xv6_rust_safestrcpy_test() {
    let failure = c"safestrcpy check: keep a final NUL, including one after a copied NUL";
    for (count, source, expected) in [
        (-1, &b""[..], &b""[..]),
        (0, &b""[..], &b""[..]),
        (1, &b""[..], &b"\0"[..]),
        (2, &b"a"[..], &b"a\0"[..]),
        (6, &b"a\0"[..], &b"a\0\0"[..]),
        (3, &b"\0"[..], &b"\0\0"[..]),
    ] {
        let reads = Cell::new(0);
        let writes = Cell::new(0);
        generated_safestrcpy::safestrcpy(
            count,
            |index| {
                require(
                    index == reads.get() && index == writes.get() && index < source.len(),
                    failure,
                );
                reads.set(index + 1);
                source[index]
            },
            |index, byte| {
                require(
                    index == writes.get() && expected.get(index) == Some(&byte),
                    failure,
                );
                require(reads.get() == (index + 1).min(source.len()), failure);
                writes.set(index + 1);
            },
        );
        require(
            reads.get() == source.len() && writes.get() == expected.len(),
            failure,
        );
    }
}

#[cfg(xv6_rust_sys_exec)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_exec_test() {
    let failure = c"sys_exec check: fetch and store through the first terminator within the slots";
    for (base, slots, fetches, stores, rejected, expected) in [
        (2, 0, &[][..], &[][..], None, false),
        (4, 4, &[Some(0)][..], &[0][..], None, true),
        (4, 4, &[None][..], &[][..], None, false),
        (
            u32::MAX - 2,
            4,
            &[Some(41), Some(0)][..],
            &[41, 0][..],
            None,
            true,
        ),
        (8, 4, &[Some(41), None][..], &[41][..], None, false),
        (8, 4, &[Some(41)][..], &[41][..], Some(0), false),
        (8, 2, &[Some(41), Some(42)][..], &[41, 42][..], None, false),
    ] {
        let reads = Cell::new(0usize);
        let writes = Cell::new(0);
        let actual = generated_sys_exec::sys_exec(
            base,
            slots,
            |address| {
                let index = reads.get();
                require(index == writes.get() && index < fetches.len(), failure);
                require(
                    address == base.wrapping_add((index as u32).wrapping_mul(4)),
                    failure,
                );
                reads.set(index + 1);
                fetches[index]
            },
            |index, word| {
                require(index == writes.get() && reads.get() == index + 1, failure);
                require(stores.get(index) == Some(&word), failure);
                writes.set(index + 1);
                rejected != Some(index)
            },
        );
        require(
            actual == expected && reads.get() == fetches.len() && writes.get() == stores.len(),
            failure,
        );
    }
}

#[cfg(xv6_rust_exec)]
#[no_mangle]
pub extern "C" fn xv6_rust_exec_test() {
    let failure = c"exec check: skip non-load headers and reject short memory or address overflow";
    for (kind, address, memory, file, expected) in [
        (0, u32::MAX, 7, 8, Ok(None)),
        (2, u32::MAX, 8, 8, Ok(None)),
        (1, 0x4000, 7, 8, Err(())),
        (1, u32::MAX, 1, 0, Err(())),
        (1, u32::MAX, 0, 0, Ok(Some(u32::MAX))),
        (1, 0x4001, 8, 8, Ok(Some(0x4009))),
        (1, 0x4000, 4096, 42, Ok(Some(0x5000))),
        (1, 0, 0, 0, Ok(Some(0))),
    ] {
        require(
            generated_exec::exec(kind, address, memory, file) == expected,
            failure,
        );
    }
}
