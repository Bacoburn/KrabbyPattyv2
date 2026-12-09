/// Dispatch shim for xv6 `namei` with `create == 0`.
///
/// Calls the caller-supplied `lookup` exactly once with `(path, false, name)`
/// and returns its result unchanged. The contents of `path` and `name` are
/// never inspected here: no path parsing, no buffer manipulation, no error
/// mapping, no loops, no retries, no `unsafe`, no allocation.
pub fn namei<T, R>(
    path: T,
    name: T,
    lookup: impl FnOnce(T, bool, T) -> R,
) -> R {
    lookup(path, false, name)
}
