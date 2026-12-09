use core::ffi::c_void;

#[repr(C)]
pub struct Pipe {
    read_open: bool,
    write_open: bool,
}

extern "C" {
    fn acquire(lock: *mut i32);
    fn release(lock: *mut i32);
    fn wakeup(channel: *mut c_void);
    fn kfree(ptr: *mut c_void);
}

pub fn pipeclose(
    read_open: bool,
    write_open: bool,
    writable: bool,
) -> (bool, bool, bool) {
    let new_read_open = if writable { read_open } else { false };
    let new_write_open = if writable { false } else { write_open };
    let both_closed = !new_read_open && !new_write_open;

    (new_read_open, new_write_open, both_closed)
}
