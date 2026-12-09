//! Rust translation of `initlock` from xv6's `kernel/spinlock.c`.

/// Translate of `initlock(struct spinlock *lk, char *name)`.
///
/// Contract: calls `assign` exactly once with the original `name`,
/// `locked = 0u32`, and `owner = None`. The saved caller PCs
/// (`pcs[0..10]`) are not observable here and must not be clobbered;
/// all field stores are performed by `assign` in the kernel adapter.
pub fn initlock<T>(name: T, assign: impl FnOnce(T, u32, Option<T>)) {
    assign(name, 0u32, None);
}
