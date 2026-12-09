use core::ffi::CStr;

pub fn pinit<T>(lock: T, init: impl FnOnce(T, &'static CStr)) {
    init(lock, c"ptable");
}
