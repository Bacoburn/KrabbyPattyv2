//! Rust translation of the xv6 `iunlock` contract.
//!
//! The kernel adapter owns the inode lifetime, the lock state, and any panic;
//! this function only sequences the adapter-supplied callbacks and applies the
//! signed reference-count test. It performs no allocation, no dereference of
//! `T`, no pointer validation, no arithmetic, and never traps.

/// Rust translation of the xv6 `iunlock` contract.
///
/// # Contract
/// - `inode`: borrowed, non-owning inode token; `None` is the C `NULL` case.
/// - `holding`: adapter-supplied lock-state query. Called at most once, and
///   only when `inode` is `Some`.
/// - `references`: adapter-supplied signed reference-count load. Called at
///   most once, and only when `holding` returned `true`. The value is bound to
///   a local and never re-fetched.
/// - `unlock`: adapter-supplied unlock action (including any C-side panic).
///   Called at most once, and only on the success path.
///
/// # Returns
/// - `false` when `inode` is `None`, when `holding` returns `false`, or when
///   the signed reference count is less than `1`.
/// - `true` exactly when `unlock` was invoked once with the same token.
///
/// The `i32` comparison is signed: a negative count fails the `< 1` test.
/// `T: Copy` is load-bearing — the token is moved by value into up to three
/// `FnOnce` closures without a borrow conflict, and all of them observe the
/// same value.
pub fn iunlock<T: Copy>(
    inode: Option<T>,
    holding: impl FnOnce(T) -> bool,
    references: impl FnOnce(T) -> i32,
    unlock: impl FnOnce(T),
) -> bool {
    // 1. Null gate: `None` returns `false` without constructing or invoking
    //    any closure.
    let token = match inode {
        Some(token) => token,
        None => return false,
    };

    // 2. Holding gate: `holding` runs at most once; a `false` result ends the
    //    call without reading the reference count or unlocking.
    if !holding(token) {
        return false;
    }

    // 3. Reference-count read: a single invocation, bound to a local so the
    //    value is reused rather than re-fetched.
    let count: i32 = references(token);

    // 4. Signed threshold test: `< 1` on a signed value covers zero and all
    //    negative counts. No checked/wrapping arithmetic is involved.
    if count < 1 {
        return false;
    }

    // 5. Success: release the lock exactly once, then report success.
    unlock(token);
    true
}
