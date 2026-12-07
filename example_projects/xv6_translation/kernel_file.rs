use super::kernel_inode_io::require;

#[path = "filealloc.rs"]
#[forbid(unsafe_code)]
mod generated_filealloc;

#[cfg(xv6_rust_filedup)]
#[path = "filedup.rs"]
#[forbid(unsafe_code)]
mod generated_filedup;

#[cfg(xv6_rust_fileclose)]
#[path = "fileclose.rs"]
#[forbid(unsafe_code)]
mod generated_fileclose;

#[no_mangle]
pub extern "C" fn xv6_rust_filealloc(slots: usize, ref_at: extern "C" fn(usize) -> i32) -> i32 {
    let slot = generated_filealloc::filealloc(slots, |index| {
        require(index < slots, c"filealloc: index outside file table");
        ref_at(index)
    });
    match slot {
        Some(index) => {
            require(index < slots, c"filealloc: invalid returned slot");
            index as i32
        }
        None => -1,
    }
}

#[cfg(xv6_rust_filedup)]
#[no_mangle]
pub extern "C" fn xv6_rust_filedup(refs: i32) -> i32 {
    generated_filedup::filedup(refs).unwrap_or(-1)
}

// Values match enum file_close_action in the C adapter.
#[cfg(xv6_rust_fileclose)]
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum CloseAction {
    Retain = 0,
    Release = 1,
    ClosePipe = 2,
    PutInode = 3,
}

/// # Safety
/// refs points at the live count under the C file-table lock.
#[cfg(xv6_rust_fileclose)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_fileclose(refs: *mut i32, kind: i32) -> i32 {
    let Some((remaining, action)) = generated_fileclose::fileclose(unsafe { *refs }, kind) else {
        return -1;
    };
    unsafe { *refs = remaining };
    action as i32
}

#[no_mangle]
pub extern "C" fn xv6_rust_filealloc_test() {
    use generated_filealloc::filealloc;

    let refs = [2, 1, 0, 0];
    let mut next = 0;
    let slot = filealloc(refs.len(), |index| {
        require(
            index == next && index < 3,
            c"filealloc check: visit slots in order and stop at the first free slot",
        );
        next += 1;
        refs[index]
    });
    require(
        slot == Some(2)
            && next == 3
            && filealloc(3, |_| 1).is_none()
            && filealloc(0, |_| {
                require(false, c"filealloc check: empty table has no slots");
                0
            })
            .is_none(),
        c"filealloc check: return the first free slot or None for a full table",
    );
}

#[cfg(xv6_rust_filedup)]
#[no_mangle]
pub extern "C" fn xv6_rust_filedup_test() {
    use generated_filedup::filedup;

    require(
        filedup(1) == Some(2)
            && filedup(7) == Some(8)
            && filedup(0).is_none()
            && filedup(-1).is_none(),
        c"filedup check: increment a live reference and reject dead files",
    );
}

#[cfg(xv6_rust_fileclose)]
#[no_mangle]
pub extern "C" fn xv6_rust_fileclose_test() {
    use generated_fileclose::fileclose;
    use CloseAction::*;

    require(
        fileclose(3, 1) == Some((2, Retain))
            && fileclose(2, 2) == Some((1, Retain))
            && fileclose(1, 1) == Some((0, ClosePipe))
            && fileclose(1, 2) == Some((0, PutInode))
            && fileclose(1, 0) == Some((0, Release))
            && fileclose(1, 7) == Some((0, Release))
            && fileclose(0, 1).is_none()
            && fileclose(-1, 2).is_none(),
        c"fileclose check: clean up only on the last reference and select the right resource",
    );
}
