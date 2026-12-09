//! Translation of xv6 `kernel/spinlock.c: release()` — control flow only.
//!
//! Every operation that touches kernel state arrives as a callback, so this
//! module contains no `unsafe`, no atomics, no pointers and no allocation.
//! The ordering contract mirrors the C function: verify ownership, clear the
//! owner bookkeeping (and the first saved PC), full memory barrier, publish
//! the release store, restore interrupts.

/// Release a held spinlock.
///
/// `holding` is called exactly once, first. When it reports the lock is not
/// held, the function returns `false` without invoking any other callback and
/// without panicking: the C-equivalent `panic("release")` is the caller's
/// decision.
///
/// Otherwise `clear_owner`, `barrier`, `unlock` and `restore_interrupts` are
/// each called exactly once, in that order, and the function returns `true`.
/// Steps after the ownership check contain no branching, no loops and no
/// re-check; a panic raised inside any callback propagates unchanged, and no
/// later callback runs.
#[must_use]
pub fn release(
    holding: impl FnOnce() -> bool,
    clear_owner: impl FnOnce(),
    barrier: impl FnOnce(),
    unlock: impl FnOnce(),
    restore_interrupts: impl FnOnce(),
) -> bool {
    // Step 1: ownership check — exactly one call to `holding`, before anything
    // else, and no other callback may run first.
    let held = holding();

    // Step 2: not-held short circuit — zero further calls, no panic.
    if !held {
        return false;
    }

    // Step 3: first mutation of lock state (owner word + `pcs[0]`).
    clear_owner();

    // Step 4: full memory barrier, strictly between clearing the owner and
    // publishing the release store.
    barrier();

    // Step 5: publish the release (the atomic store that makes the lock free).
    unlock();

    // Step 6: re-enable interrupts, then report success.
    restore_interrupts();

    true
}
