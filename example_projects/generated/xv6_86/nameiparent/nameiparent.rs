// Translated from: xv6 sysfile/proc.c :: nameiparent
// Contract: call `lookup` exactly once with (path, true, name); return R verbatim.

/// Resolve the parent directory of `path`, forwarding the caller's `name` buffer
/// to the kernel adapter's resolver (xv6 `namex`).
///
/// `lookup` is invoked exactly once with the arguments in positional order
/// `(path, true, name)`. The `nameiparent` flag is the constant `true` and is
/// not caller-configurable, matching the C original which passes the literal
/// `1` to `namex`. The resolver's result is returned unchanged: no conversion,
/// no clamping, no sign adjustment, no normalization.
///
/// This function performs no path inspection, splitting, length checking,
/// indexing, arithmetic, allocation, or I/O. All path semantics live in
/// `lookup`, i.e. in the kernel adapter.
///
/// # Panics
/// Panics only if `lookup` panics; this function introduces no panic path of
/// its own. Such a panic is a kernel abort and is never caught here.
#[inline]
pub fn nameiparent<T, R>(
    path: T,
    name: T,
    lookup: impl FnOnce(T, bool, T) -> R,
) -> R {
    let resolved = lookup(path, true, name);
    resolved
}
