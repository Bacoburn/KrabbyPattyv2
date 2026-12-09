pub fn kvmalloc<T: 'static>(
    allocate: impl FnOnce() -> T,
    install: impl FnOnce(T),
    activate: impl FnOnce(),
) {
    let value = allocate();
    install(value);
    activate();
}
