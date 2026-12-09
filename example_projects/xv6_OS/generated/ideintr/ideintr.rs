pub fn ideintr<T: Copy>(
    request: Option<(T, bool)>,
    ready: impl FnOnce() -> bool,
    read: impl FnOnce(T),
    finish: impl FnOnce(T),
    start_next: impl FnOnce(),
) {
    if let Some((token, dirty)) = request {
        if !dirty {
            if ready() {
                read(token);
            }
        }
        finish(token);
        start_next();
    }
}
