pub fn sys_pipe(
    allocate_read: impl FnOnce() -> i32,
    allocate_write: impl FnOnce() -> i32,
) -> bool {
    let read_fd = allocate_read();
    if read_fd < 0 {
        return false;
    }
    
    let write_fd = allocate_write();
    if write_fd < 0 {
        return false;
    }
    
    true
}
