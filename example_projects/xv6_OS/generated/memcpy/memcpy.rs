pub fn memcpy<T>(
    destination: T,
    source: T,
    count: usize,
    move_bytes: impl FnOnce(T, T, usize) -> T,
) -> T {
    move_bytes(destination, source, count)
}
