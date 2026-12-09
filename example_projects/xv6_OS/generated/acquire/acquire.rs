//! xv6 lock acquisition control flow, abstracted behind callbacks.
//!
//! All architecture-specific behavior (interrupt masking, the atomic exchange,
//! the barrier, CPU/stack recording, and the panic on failure) lives in the C
//! adapter. This module contains only the ordering of the operations:
//!
//! 1. disable interrupts
//! 2. check ownership exactly once; if held, return `false`
//! 3. spin on the exchange until it reports the lock is free
//! 4. execute the barrier exactly once
//! 5. return `true`

use core::hint::spin_loop;

/// Acquire a lock following the xv6 `acquire` protocol.
///
/// # Contract
/// - `disable_interrupts` is invoked exactly once, first, before any state is
///   inspected.
/// - `holding` is invoked exactly once. If it reports `true`, the function
///   returns `false` immediately: no `exchange` call and no `barrier` call.
/// - `exchange` is invoked repeatedly until it returns `0`; a non-zero return
///   value means the lock is still held and the spin continues. There is no
///   timeout, backoff, or yield, per spec.
/// - `barrier` is invoked exactly once, only on the successful path, after the
///   exchange has reported `0`.
/// - The function returns `true` on acquisition and `false` when the lock was
///   already held.
///
/// No static or global state is touched; all state lives behind the callbacks.
pub fn acquire(
    disable_interrupts: impl FnOnce(),
    holding: impl FnOnce() -> bool,
    exchange: impl FnMut() -> u32,
    barrier: impl FnOnce(),
) -> bool {
    // STEP 1: interrupts off before any state inspection.
    disable_interrupts();

    // STEP 2: ownership check, exactly once, with an immediate early return.
    if holding() {
        return false;
    }

    // STEP 3: busy-wait until the exchange reports the lock is free.
    let mut exchange = exchange;
    loop {
        if exchange() == 0 {
            break;
        }
        spin_loop();
    }

    // STEP 4: barrier fires after acquisition, exactly once.
    barrier();

    // STEP 5: acquired.
    true
}
