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

#[cfg(xv6_rust_filestat)]
#[path = "filestat.rs"]
#[forbid(unsafe_code)]
mod generated_filestat;

#[cfg(xv6_rust_fdalloc)]
#[path = "fdalloc.rs"]
#[forbid(unsafe_code)]
mod generated_fdalloc;

#[cfg(xv6_rust_argfd)]
#[path = "argfd.rs"]
#[forbid(unsafe_code)]
mod generated_argfd;

#[cfg(xv6_rust_sys_dup)]
#[path = "sys_dup.rs"]
#[forbid(unsafe_code)]
mod generated_sys_dup;

#[cfg(xv6_rust_sys_read)]
#[path = "sys_read.rs"]
#[forbid(unsafe_code)]
mod generated_sys_read;

#[cfg(xv6_rust_sys_write)]
#[path = "sys_write.rs"]
#[forbid(unsafe_code)]
mod generated_sys_write;

#[cfg(xv6_rust_sys_fstat)]
#[path = "sys_fstat.rs"]
#[forbid(unsafe_code)]
mod generated_sys_fstat;

#[cfg(xv6_rust_sys_close)]
#[path = "sys_close.rs"]
#[forbid(unsafe_code)]
mod generated_sys_close;

#[cfg(xv6_rust_sys_mkdir)]
#[path = "sys_mkdir.rs"]
#[forbid(unsafe_code)]
mod generated_sys_mkdir;

#[cfg(xv6_rust_sys_mknod)]
#[path = "sys_mknod.rs"]
#[forbid(unsafe_code)]
mod generated_sys_mknod;

#[cfg(xv6_rust_sys_chdir)]
#[path = "sys_chdir.rs"]
#[forbid(unsafe_code)]
mod generated_sys_chdir;

#[cfg(xv6_rust_sys_pipe)]
#[path = "sys_pipe.rs"]
#[forbid(unsafe_code)]
mod generated_sys_pipe;

#[cfg(xv6_rust_pipeclose)]
#[path = "pipeclose.rs"]
#[forbid(unsafe_code)]
mod generated_pipeclose;

#[cfg(xv6_rust_pipealloc)]
#[path = "pipealloc.rs"]
#[forbid(unsafe_code)]
mod generated_pipealloc;

#[cfg(xv6_rust_piperead)]
#[path = "piperead.rs"]
#[forbid(unsafe_code)]
mod generated_piperead;

#[cfg(xv6_rust_pipewrite)]
#[path = "pipewrite.rs"]
#[forbid(unsafe_code)]
mod generated_pipewrite;

#[cfg(xv6_rust_fdalloc)]
type FilePtr = *mut core::ffi::c_void;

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

#[cfg(xv6_rust_filestat)]
#[no_mangle]
pub extern "C" fn xv6_rust_filestat(kind: i32) -> i32 {
    i32::from(generated_filestat::filestat(kind))
}

/// # Safety
/// table points to the current process's live descriptor array of length len.
/// No descriptor slot changes while Rust reads the array.
#[cfg(xv6_rust_fdalloc)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_fdalloc(table: *const FilePtr, len: usize) -> i32 {
    let table = unsafe { core::slice::from_raw_parts(table, len) };
    let Some(index) = generated_fdalloc::fdalloc(table.len(), |index| !table[index].is_null())
    else {
        return -1;
    };
    require(
        table.get(index).is_some_and(|file| file.is_null()),
        c"fdalloc: returned slot must be free",
    );
    index as i32
}

/// # Safety
/// table points to the current process's stable descriptor array of length len.
#[cfg(xv6_rust_argfd)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_argfd(fd: i32, table: *const FilePtr, len: usize) -> FilePtr {
    let table = unsafe { core::slice::from_raw_parts(table, len) };
    let Some(index) = generated_argfd::argfd(fd, table.len(), |index| !table[index].is_null())
    else {
        return core::ptr::null_mut();
    };
    require(
        index == fd as usize,
        c"argfd: returned a different descriptor",
    );
    table[index]
}

/// # Safety
/// C fetched a live file reference. The callbacks operate on that file,
/// reserving a descriptor and then retaining its reference on success.
#[cfg(xv6_rust_sys_dup)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_dup(
    file: FilePtr,
    allocate: unsafe extern "C" fn(FilePtr) -> i32,
    retain: unsafe extern "C" fn(FilePtr) -> FilePtr,
) -> i32 {
    generated_sys_dup::sys_dup(
        || unsafe { allocate(file) },
        || {
            unsafe { retain(file) };
        },
    )
}

#[cfg(xv6_rust_sys_read)]
type SyscallArgsPtr = *mut core::ffi::c_void;

#[cfg(xv6_rust_sys_read)]
extern "C" {
    fn xv6_arg_file(args: SyscallArgsPtr) -> i32;
    fn xv6_arg_count(count: *mut i32) -> i32;
    fn xv6_arg_buffer(args: SyscallArgsPtr, count: i32) -> i32;
}

#[cfg(xv6_rust_sys_read)]
fn syscall_count() -> Option<i32> {
    let mut count = 0;
    // SAFETY: C reads the current syscall argument and writes only this local.
    (unsafe { xv6_arg_count(&mut count) } != 0).then_some(count)
}

/// # Safety
/// args points to C's exclusive syscall argument state for this call.
#[cfg(xv6_rust_sys_read)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_read(args: SyscallArgsPtr) -> i32 {
    generated_sys_read::sys_read(
        || unsafe { xv6_arg_file(args) != 0 },
        syscall_count,
        |count| unsafe { xv6_arg_buffer(args, count) != 0 },
    )
    .unwrap_or(-1)
}

/// # Safety
/// args points to C's exclusive syscall argument state for this call.
#[cfg(xv6_rust_sys_write)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_write(args: SyscallArgsPtr) -> i32 {
    generated_sys_write::sys_write(
        || unsafe { xv6_arg_file(args) != 0 },
        syscall_count,
        |count| unsafe { xv6_arg_buffer(args, count) != 0 },
    )
    .unwrap_or(-1)
}

/// # Safety
/// args points to C's exclusive syscall argument state for this call.
#[cfg(xv6_rust_sys_fstat)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_fstat(args: SyscallArgsPtr, stat_size: i32) -> i32 {
    i32::from(generated_sys_fstat::sys_fstat(
        stat_size,
        || unsafe { xv6_arg_file(args) != 0 },
        |size| unsafe { xv6_arg_buffer(args, size) != 0 },
    ))
}

#[cfg(xv6_rust_sys_close)]
extern "C" {
    fn xv6_close_lookup(args: SyscallArgsPtr) -> i32;
    fn xv6_close_detach(args: SyscallArgsPtr, fd: i32);
}

/// # Safety
/// args points to C's exclusive close state for the calling process.
#[cfg(xv6_rust_sys_close)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_close(args: SyscallArgsPtr) {
    generated_sys_close::sys_close(
        || {
            let fd = unsafe { xv6_close_lookup(args) };
            (fd >= 0).then_some(fd)
        },
        |fd| unsafe { xv6_close_detach(args, fd) },
    );
}

#[cfg(xv6_rust_sys_mkdir)]
#[repr(C)]
pub struct InodeSpec {
    kind: i16,
    major: i16,
    minor: i16,
}

#[cfg(xv6_rust_sys_mkdir)]
type UserPathOut = *mut *mut core::ffi::c_char;

#[cfg(xv6_rust_sys_mkdir)]
extern "C" {
    fn argstr(index: i32, output: UserPathOut) -> i32;
}

#[cfg(xv6_rust_sys_mknod)]
extern "C" {
    fn argint(index: i32, output: *mut i32) -> i32;
}

#[cfg(xv6_rust_sys_mkdir)]
unsafe fn fetch_path(path: UserPathOut, checked: &mut bool) -> bool {
    *checked = unsafe { argstr(0, path) } >= 0;
    *checked
}

#[cfg(xv6_rust_sys_mkdir)]
unsafe fn store_inode_spec(
    spec: *mut InodeSpec,
    requested: Option<(i16, i16, i16)>,
    checked: bool,
) -> i32 {
    let Some((kind, major, minor)) = requested else {
        return 0;
    };
    if !checked {
        return 0;
    }
    unsafe { spec.write(InodeSpec { kind, major, minor }) };
    1
}

/// # Safety
/// path and spec point to writable, disjoint outputs owned by the C syscall.
#[cfg(xv6_rust_sys_mkdir)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_mkdir(path: UserPathOut, spec: *mut InodeSpec) -> i32 {
    let mut checked = false;
    let request = generated_sys_mkdir::sys_mkdir(|| unsafe { fetch_path(path, &mut checked) });
    unsafe { store_inode_spec(spec, request, checked) }
}

#[cfg(xv6_rust_sys_mknod)]
fn device_number(index: i32) -> Option<i32> {
    let mut value = 0;
    // SAFETY: C reads this syscall argument and writes only this local.
    (unsafe { argint(index, &mut value) } == 0).then_some(value)
}

/// # Safety
/// path and spec point to writable, disjoint outputs owned by the C syscall.
#[cfg(xv6_rust_sys_mknod)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_mknod(path: UserPathOut, spec: *mut InodeSpec) -> i32 {
    let mut checked = false;
    let request = generated_sys_mknod::sys_mknod(
        || unsafe { fetch_path(path, &mut checked) },
        || device_number(1),
        || device_number(2),
    );
    unsafe { store_inode_spec(spec, request, checked) }
}

#[cfg(xv6_rust_sys_chdir)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_chdir(kind: i16) -> i32 {
    i32::from(generated_sys_chdir::sys_chdir(kind))
}

#[cfg(xv6_rust_sys_pipe)]
extern "C" {
    fn xv6_pipe_read_fd(args: SyscallArgsPtr) -> i32;
    fn xv6_pipe_write_fd(args: SyscallArgsPtr) -> i32;
}

/// # Safety
/// args points to C's exclusive state containing the two live pipe files.
#[cfg(xv6_rust_sys_pipe)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_sys_pipe(args: SyscallArgsPtr) -> i32 {
    i32::from(generated_sys_pipe::sys_pipe(
        || unsafe { xv6_pipe_read_fd(args) },
        || unsafe { xv6_pipe_write_fd(args) },
    ))
}

/// # Safety
/// The two pointers refer to disjoint live flags protected by the pipe lock.
#[cfg(xv6_rust_pipeclose)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_pipeclose(
    read_open: *mut i32,
    write_open: *mut i32,
    writable: i32,
) -> i32 {
    let (read, write, free) = generated_pipeclose::pipeclose(
        unsafe { *read_open } != 0,
        unsafe { *write_open } != 0,
        writable != 0,
    );
    unsafe {
        *read_open = i32::from(read);
        *write_open = i32::from(write);
    }
    i32::from(free)
}

#[cfg(xv6_rust_pipealloc)]
extern "C" {
    fn xv6_pipe_alloc_read(args: SyscallArgsPtr) -> i32;
    fn xv6_pipe_alloc_write(args: SyscallArgsPtr) -> i32;
    fn xv6_pipe_alloc_buffer(args: SyscallArgsPtr) -> i32;
}

/// # Safety
/// args points to the C caller's exclusive state for allocating a pipe.
#[cfg(xv6_rust_pipealloc)]
#[no_mangle]
pub unsafe extern "C" fn xv6_rust_pipealloc(args: SyscallArgsPtr) -> i32 {
    i32::from(generated_pipealloc::pipealloc(
        || unsafe { xv6_pipe_alloc_read(args) != 0 },
        || unsafe { xv6_pipe_alloc_write(args) != 0 },
        || unsafe { xv6_pipe_alloc_buffer(args) != 0 },
    ))
}

#[cfg(xv6_rust_piperead)]
#[no_mangle]
pub extern "C" fn xv6_rust_piperead(
    nread: u32,
    nwrite: u32,
    write_open: i32,
    requested: i32,
) -> i32 {
    let Some(count) = generated_piperead::piperead(nread, nwrite, write_open != 0, requested)
    else {
        return -1;
    };
    require(
        count <= requested.max(0) as u32 && count <= nwrite.wrapping_sub(nread),
        c"piperead: count exceeds the request or unread bytes",
    );
    count as i32
}

#[cfg(xv6_rust_pipewrite)]
#[no_mangle]
pub extern "C" fn xv6_rust_pipewrite(
    nread: u32,
    nwrite: u32,
    remaining: u32,
    capacity: u32,
) -> u32 {
    let count = generated_pipewrite::pipewrite(nread, nwrite, remaining, capacity);
    require(
        count <= remaining
            && capacity
                .checked_sub(nwrite.wrapping_sub(nread))
                .is_some_and(|space| count <= space),
        c"pipewrite: count exceeds the request or pipe space",
    );
    count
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

#[cfg(xv6_rust_filestat)]
#[no_mangle]
pub extern "C" fn xv6_rust_filestat_test() {
    use generated_filestat::filestat;

    require(
        filestat(2) && !filestat(1) && !filestat(0) && !filestat(-1) && !filestat(3),
        c"filestat check: only inode files support file metadata",
    );
}

#[cfg(xv6_rust_fdalloc)]
#[no_mangle]
pub extern "C" fn xv6_rust_fdalloc_test() {
    use generated_fdalloc::fdalloc;

    let mut next = 0;
    let slot = fdalloc(4, |index| {
        require(
            index == next && index < 3,
            c"fdalloc check: visit slots in order and stop at the first free descriptor",
        );
        next += 1;
        index < 2
    });
    require(
        slot == Some(2)
            && next == 3
            && fdalloc(3, |_| false) == Some(0)
            && fdalloc(3, |_| true).is_none()
            && fdalloc(0, |_| {
                require(false, c"fdalloc check: empty table has no descriptors");
                true
            })
            .is_none(),
        c"fdalloc check: select the first free slot or report a full table",
    );
}

#[cfg(xv6_rust_argfd)]
#[no_mangle]
pub extern "C" fn xv6_rust_argfd_test() {
    use generated_argfd::argfd;

    for fd in [-1, 4, i32::MAX] {
        let result = argfd(fd, 4, |_| {
            require(
                false,
                c"argfd check: reject out-of-range descriptors before reading any slot",
            );
            false
        });
        require(
            result.is_none(),
            c"argfd check: return None for an invalid descriptor",
        );
    }
    let mut checked = false;
    let found = argfd(3, 4, |index| {
        checked = index == 3;
        true
    });
    require(
        found == Some(3) && checked && argfd(0, 4, |_| false).is_none(),
        c"argfd check: return only the requested descriptor when its slot is occupied",
    );
}

#[cfg(xv6_rust_sys_dup)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_dup_test() {
    use core::cell::Cell;
    use generated_sys_dup::sys_dup;

    for descriptor in [0, 3, -1] {
        let calls = Cell::new(0);
        let result = sys_dup(
            || {
                calls.set(1);
                descriptor
            },
            || {
                require(
                    calls.get() == 1 && descriptor >= 0,
                    c"sys_dup check: retain only after successfully allocating a descriptor",
                );
                calls.set(2);
            },
        );
        require(
            result == descriptor && calls.get() == if descriptor < 0 { 1 } else { 2 },
            c"sys_dup check: return the allocated descriptor and retain exactly once on success",
        );
    }
}

#[cfg(xv6_rust_sys_read)]
fn check_transfer_args(
    parse: impl Fn(&dyn Fn() -> bool, &dyn Fn() -> Option<i32>, &dyn Fn(i32) -> bool) -> Option<i32>,
    failure: &core::ffi::CStr,
) {
    use core::cell::Cell;

    for (found, count, accepted, expected, calls) in [
        (false, Some(7), true, None, 1),
        (true, None, true, None, 2),
        (true, Some(-1), false, None, 3),
        (true, Some(7), false, None, 3),
        (true, Some(0), true, Some(0), 3),
        (true, Some(7), true, Some(7), 3),
    ] {
        let phase = Cell::new(0);
        let result = parse(
            &|| {
                require(phase.replace(1) == 0, failure);
                found
            },
            &|| {
                require(phase.replace(2) == 1 && found, failure);
                count
            },
            &|length| {
                require(phase.replace(3) == 2 && count == Some(length), failure);
                accepted
            },
        );
        require(result == expected && phase.get() == calls, failure);
    }
}

#[cfg(xv6_rust_sys_read)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_read_test() {
    check_transfer_args(
        |lookup, count, buffer| generated_sys_read::sys_read(lookup, count, buffer),
        c"sys_read check: look up the file, fetch the count, then validate that exact span",
    );
}

#[cfg(xv6_rust_sys_write)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_write_test() {
    check_transfer_args(
        |lookup, count, buffer| generated_sys_write::sys_write(lookup, count, buffer),
        c"sys_write check: look up the file, fetch the count, then validate that exact span",
    );
}

#[cfg(xv6_rust_sys_fstat)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_fstat_test() {
    use core::cell::Cell;
    use generated_sys_fstat::sys_fstat;

    let failure = c"sys_fstat check: validate the supplied size only after a successful lookup";
    for (found, size, accepted) in [(false, 20, true), (true, 20, false), (true, 36, true)] {
        let phase = Cell::new(0);
        let result = sys_fstat(
            size,
            || {
                require(phase.replace(1) == 0, failure);
                found
            },
            |length| {
                require(phase.replace(2) == 1 && found && length == size, failure);
                accepted
            },
        );
        require(
            result == (found && accepted) && phase.get() == if found { 2 } else { 1 },
            failure,
        );
    }
}

#[cfg(xv6_rust_sys_close)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_close_test() {
    use core::cell::Cell;
    use generated_sys_close::sys_close;

    for descriptor in [None, Some(0), Some(5)] {
        let phase = Cell::new(0);
        let failure = c"sys_close check: look up once and detach only the returned descriptor";
        sys_close(
            || {
                require(phase.replace(1) == 0, failure);
                descriptor
            },
            |fd| require(phase.replace(2) == 1 && descriptor == Some(fd), failure),
        );
        require(
            phase.get() == if descriptor.is_some() { 2 } else { 1 },
            failure,
        );
    }
}

#[cfg(xv6_rust_sys_mkdir)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_mkdir_test() {
    use generated_sys_mkdir::sys_mkdir;

    let mut checked = false;
    let requested = sys_mkdir(|| {
        checked = true;
        true
    });
    require(
        checked && requested == Some((1, 0, 0)) && sys_mkdir(|| false).is_none(),
        c"sys_mkdir check: validate the path and request a directory with zero device numbers",
    );
}

#[cfg(xv6_rust_sys_mknod)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_mknod_test() {
    use core::cell::Cell;
    use generated_sys_mknod::sys_mknod;

    for (path_ok, major, minor, expected, steps) in [
        (false, Some(1), Some(2), None, 1),
        (true, None, Some(2), None, 2),
        (true, Some(1), None, None, 3),
        (true, Some(7), Some(9), Some((3, 7, 9)), 3),
        (true, Some(0x1_ffff), Some(-2), Some((3, -1, -2)), 3),
    ] {
        let phase = Cell::new(0);
        let failure =
            c"sys_mknod check: read path, major, then minor and preserve signed 16-bit conversion";
        let result = sys_mknod(
            || {
                require(phase.replace(1) == 0, failure);
                path_ok
            },
            || {
                require(phase.replace(2) == 1 && path_ok, failure);
                major
            },
            || {
                require(phase.replace(3) == 2 && major.is_some(), failure);
                minor
            },
        );
        require(result == expected && phase.get() == steps, failure);
    }
}

#[cfg(xv6_rust_sys_chdir)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_chdir_test() {
    use generated_sys_chdir::sys_chdir;

    require(
        sys_chdir(1) && !sys_chdir(0) && !sys_chdir(2) && !sys_chdir(3) && !sys_chdir(-1),
        c"sys_chdir check: accept only a directory inode",
    );
}

#[cfg(xv6_rust_sys_pipe)]
#[no_mangle]
pub extern "C" fn xv6_rust_sys_pipe_test() {
    use core::cell::Cell;
    use generated_sys_pipe::sys_pipe;

    for (read, write) in [(-1, 3), (0, -1), (0, 3), (2, 5)] {
        let phase = Cell::new(0);
        let failure =
            c"sys_pipe check: allocate the read descriptor first and require both descriptors";
        let result = sys_pipe(
            || {
                require(phase.replace(1) == 0, failure);
                read
            },
            || {
                require(phase.replace(2) == 1 && read >= 0, failure);
                write
            },
        );
        require(
            result == (read >= 0 && write >= 0) && phase.get() == if read >= 0 { 2 } else { 1 },
            failure,
        );
    }
}

#[cfg(xv6_rust_pipeclose)]
#[no_mangle]
pub extern "C" fn xv6_rust_pipeclose_test() {
    use generated_pipeclose::pipeclose;

    require(
        pipeclose(true, true, true) == (true, false, false)
            && pipeclose(true, true, false) == (false, true, false)
            && pipeclose(false, true, true) == (false, false, true)
            && pipeclose(true, false, false) == (false, false, true)
            && pipeclose(true, false, true) == (true, false, false)
            && pipeclose(false, true, false) == (false, true, false),
        c"pipeclose check: close only the selected end and free only after both ends close",
    );
}

#[cfg(xv6_rust_pipealloc)]
#[no_mangle]
pub extern "C" fn xv6_rust_pipealloc_test() {
    use core::cell::Cell;
    use generated_pipealloc::pipealloc;

    for successful in 0..=3 {
        let calls = Cell::new(0);
        let failure =
            c"pipealloc check: allocate read file, write file, then buffer and stop on failure";
        let result = pipealloc(
            || {
                require(calls.replace(1) == 0, failure);
                successful >= 1
            },
            || {
                require(calls.replace(2) == 1 && successful >= 1, failure);
                successful >= 2
            },
            || {
                require(calls.replace(3) == 2 && successful >= 2, failure);
                successful == 3
            },
        );
        require(
            result == (successful == 3) && calls.get() == (successful + 1).min(3),
            failure,
        );
    }
}

#[cfg(xv6_rust_piperead)]
#[no_mangle]
pub extern "C" fn xv6_rust_piperead_test() {
    use generated_piperead::piperead;

    require(
        piperead(4, 4, true, 0).is_none()
            && piperead(4, 4, true, -1).is_none()
            && piperead(4, 4, false, 8) == Some(0)
            && piperead(4, 8, true, -1) == Some(0)
            && piperead(4, 8, false, 8) == Some(4)
            && piperead(u32::MAX - 2, 2, true, 8) == Some(5)
            && piperead(u32::MAX - 2, 2, true, 3) == Some(3),
        c"piperead check: wait only on an open empty pipe, then bound reads across counter wrap",
    );
}

#[cfg(xv6_rust_pipewrite)]
#[no_mangle]
pub extern "C" fn xv6_rust_pipewrite_test() {
    use generated_pipewrite::pipewrite;

    require(
        pipewrite(7, 7, 2, 512) == 2
            && pipewrite(7, 7, 0, 512) == 0
            && pipewrite(7, 517, 8, 512) == 2
            && pipewrite(7, 519, 8, 512) == 0
            && pipewrite(u32::MAX - 2, 2, 512, 512) == 507
            && pipewrite(u32::MAX - 1, 510, 1, 512) == 0
            && pipewrite(20, 26, 9, 8) == 2,
        c"pipewrite check: fit the request into free ring space, including wrapped counters",
    );
}
