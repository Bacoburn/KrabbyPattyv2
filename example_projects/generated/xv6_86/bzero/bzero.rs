pub fn bzero<T: Copy>(
    load: impl FnOnce() -> T,
    clear: impl FnOnce(T),
    log: impl FnOnce(T),
    release: impl FnOnce(T),
) {
    let token = load();
    clear(token);
    log(token);
    release(token);
}
