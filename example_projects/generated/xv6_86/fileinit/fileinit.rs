pub fn fileinit<T>(
    lock: T,
    init: impl FnOnce(T, &'static core::ffi::CStr),
) {
    init(lock, c"ftable");
}
