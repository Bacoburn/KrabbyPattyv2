const O_RDONLY: i32 = 0;
const O_WRONLY: i32 = 1;
const O_RDWR: i32 = 2;
const O_CREATE: i32 = 0x200;

pub fn sys_open<T, F>(
    mode: i32,
    acquire: impl FnOnce(bool) -> Option<(T, bool)>,
    allocate_fd: impl FnOnce(T) -> Option<F>,
) -> Option<(F, bool, bool)> {
    let is_create = (mode & O_CREATE) != 0;
    let (token, is_dir) = acquire(is_create)?;
    
    // Reject directories unless mode is exactly O_RDONLY
    if is_dir && mode != O_RDONLY {
        return None;
    }
    
    let fd_token = allocate_fd(token)?;
    
    // Compute flags per xv6 semantics
    let readable = (mode & O_WRONLY) == 0;
    let writable = (mode & (O_WRONLY | O_RDWR)) != 0;
    
    Some((fd_token, readable, writable))
}
