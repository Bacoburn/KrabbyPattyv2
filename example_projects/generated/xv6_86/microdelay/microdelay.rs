/// Preserves the xv6 empty-implementation semantics.
///
/// The original xv6 kernel leaves this function as a no-op.
/// We preserve that exactly: no I/O, no spin-loop, no yield,
/// no inspection of `us`.
pub fn microdelay(_us: i32) {
    // Intentionally empty — matches xv6 semantics.
}
