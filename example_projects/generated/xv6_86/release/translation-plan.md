# Translation brief: xv6 `release()` (spinlock) → Rust

## 0. Purpose and translation boundary

The C function under translation is the spinlock release path: it verifies the caller actually holds the lock, clears the lock's owner bookkeeping and first debug PC, emits a memory barrier plus the atomic release store that publishes `locked = 0`, and restores the interrupt state that `acquire()` disabled. C reports the ownership violation with `panic("release")`.

The Rust target is **control flow only**. Every operation that touches kernel state is injected as a callback. This keeps the generated function free of `unsafe`, of atomics intrinsics, and of any pointer to a `Spinlock`, while preserving the C ordering exactly.

| Concern | Kernel adapter (hand-written) | Generated `release` |
|---|---|---|
| Reading `lk->locked`, `lk->cpu`, `mycpu()` | supplies `holding` | calls it once |
| Clearing owner + `pcs[0]` | supplies `clear_owner` | calls it once, first |
| `mpbarrier()` / `__sync_synchronize()` / `mfence` | supplies `barrier` | calls it once, second |
| Atomic release store `locked = 0` (`xchg`/`store(Release)`) | supplies `unlock` | calls it once, third |
| `pop_off()` / `popcli()` | supplies `restore_interrupts` | calls it once, last |
| `panic("release")` when not held | caller of `release` decides | returns `false`, does **not** panic |
| Choosing the lock, capturing it in closures | adapter | never sees it |
| `#[no_mangle] extern "C"` shim, `unsafe`, alignment, `volatile` | adapter | none of these appear |

---

## 1. Exact signature (do not vary)

```rust
pub fn release(
    holding: impl FnOnce() -> bool,
    clear_owner: impl FnOnce(),
    barrier: impl FnOnce(),
    unlock: impl FnOnce(),
    restore_interrupts: impl FnOnce(),
) -> bool
```

Rules for the second pass:

* Exactly five parameters, in this order, all `impl FnOnce() -> …` taking **no arguments**.
* Return type is `bool` — not `Result`, not `Option`, not `()`. `false` = "lock was not held"; `true` = "release completed".
* No generics beyond the five `impl FnOnce` bounds; no `where` clauses; no lifetime parameters; no `const` generics.
* No `unsafe fn`, no `extern "C"` on this function (an `extern "C"` wrapper is adapter work).
* `#[must_use]` may be added; it changes no semantics.

## 2. Integer widths and value contract (binds the adapter, constrains the generated calls)

| C entity | Rust width used by adapter | Domain / rule |
|---|---|---|
| `int locked` | `i32`, 4 bytes, align 4 | domain `{0, 1}`; C truthiness is `!= 0`; the store writes the **integer** `0`, never a `bool` |
| `int cpu` | `i32` | `mycpu()` value, or `-1` when no CPU is current |
| `uint pcs[NPCS]` (x86 xv6 `uint`) | `[u32; NPCS]`, `NPCS = 10` | `release` clears index `0` only |
| `npcs` | `usize` | never mutated by this path |
| `mycpu()` | `i32` | not called by generated code |
| C `void` return | Rust `bool` | the only value crossing back; **no integer is returned or accepted** |

Do not widen to `i64`/`usize`/`isize` in the adapter, and do not let `bool` replace an `i32` state word: the atomic store's width and alignment are observable by other CPUs.

## 3. Control-flow steps (numbered; the second pass must be structurally 1:1)

1. **Ownership check.** Call `holding` **exactly once**, before anything else. Bind the result. No other callback may run before this call; no interrupt-state change may occur here.
2. **Not-held short circuit.** If `holding` yielded `false`, `return false` immediately. Steps 3–6 must make **zero** calls. Do not use `&&`/`||` chaining that could call anything twice; do not panic; do not log.
3. **Clear owner.** Call `clear_owner` **exactly once**. This is the first mutation of lock state.
4. **Memory barrier.** Call `barrier` **exactly once**. It sits strictly between `clear_owner` and `unlock`; the fence lives inside the adapter's closure, not here.
5. **Publish release.** Call `unlock` **exactly once**.
6. **Restore interrupts and return.** Call `restore_interrupts` **exactly once**, then `return true`.

Steps 3–6 contain no branching, no loops, no early exit, no retry, and no re-check of ownership. There is no path in which any of the five closures is called twice, and no path in which `holding` is skipped.

## 4. Ownership, capture, and effect rules

* All five closures are consumed by value (moved in). Never copy, clone, store in a `static`/`thread_local`, spawn, or retain them; local sequencing only.
* `FnOnce` already prevents double invocation at compile time; the function must still **call each one explicitly and exactly once**, in the order of §3.
* No re-entrancy guard, no recursion, no `catch_unwind`, no `panic!` anywhere in the generated body. A panic raised inside any callback propagates to the caller unchanged; by construction no later callback runs.
* The function performs no arithmetic, no comparison other than the `if` on the `bool` from step 1, and no allocation.
* No `unsafe`, no pointer arithmetic, no `core::sync::atomic`, no `intrinsics::` — the ordering guarantee here is *call order*, not machine ordering.

## 5. C behavior to preserve / deliberately change

* **Preserve:** the check-before-mutate order; owner cleared before the barrier; barrier before the release store; interrupts restored last; a single-pass release (no spin, no retry, no re-check); `pcs[0]` cleared before the lock becomes visible as free.
* **Change (intentional, adapter must compensate):** C's `panic("release")` becomes `return false`. Any C-compatible caller shim must turn `false` into the panic/"release" abort, or the behavior is silently lost.
* **Out of scope:** `acquire`, `held`, `push_off`/`pop_off` bookkeeping, interrupt masking around the store. The adapter must guarantee that interrupts are already disabled when `unlock` runs, and that `restore_interrupts` is what re-enables them.

## 6. Edge cases the second pass and its tests must check

1. `holding → false`: return `false`; assert the other four closures were never called (counters at zero).
2. `holding → true`: assert the recorded call sequence is exactly `["clear_owner", "barrier", "unlock", "restore_interrupts"]`, each count `1`, and `holding` count `1`.
3. `holding` panics: panic propagates; no mutation callbacks ran.
4. A callback panics (each of the four): panic propagates; subsequent callbacks did not run; the function does not swallow or convert it.
5. Closures that record into a shared `Vec<&'static str>`: confirm the function does not reorder them (keep the body `#[inline(never)]` while verifying ordering; revisit for the release build).
6. Confirm no closure can observe a partially-cleared lock from *this* function's ordering — i.e., the function never interleaves a call between `barrier` and `unlock`.
7. Confirm the function is `const`-free of state: calling it twice with fresh closures is independent.
8. Confirm zero-size / no-op closures (`|| {}`, `|| false`, `|| true`) compile and still obey the counts — the ordering rules must not depend on the closures doing real work.

## 7. Skeleton for the second pass (body intentionally empty)

```rust
//! Translated from xv6 kernel/spinlock.c: release().
//! Width contract (see brief §2):
//!   locked: i32 (domain {0,1}, align 4)   cpu: i32 (-1 == none)
//!   pcs: [u32; NPCS], NPCS = 10, index 0 cleared by `clear_owner`
//! Ordering contract: holding, then clear_owner, barrier, unlock,
//!   restore_interrupts. `holding` is called exactly once on every path.

pub const NPCS: usize = 10;
pub type LockWord = i32; // `int locked`
pub type OwnerWord = i32; // `int cpu`
pub type Vaddr = u32; // x86 xv6 `uint` (pcs entries)

/// Release a held spinlock.
///
/// Returns `true` when the lock was held and the release sequence ran.
/// Returns `false` when [`holding`] reports the lock is not held; in that
/// case no other callback is invoked and the caller decides how to report
/// the C-equivalent `panic("release")`.
#[must_use]
pub fn release(
    holding: impl FnOnce() -> bool,
    clear_owner: impl FnOnce(),
    barrier: impl FnOnce(),
    unlock: impl FnOnce(),
    restore_interrupts: impl FnOnce(),
) -> bool {
    // PASS 2 — step 1: ownership check, exactly one call to `holding`.
    // PASS 2 — step 2: if not held, return false; steps 3-6 make zero calls.
    // PASS 2 — step 3: clear_owner, exactly once (owner + pcs[0]).
    // PASS 2 — step 4: barrier, exactly once (full fence, adapter-supplied).
    // PASS 2 — step 5: unlock, exactly once (atomic release store of 0).
    // PASS 2 — step 6: restore_interrupts, exactly once, then return true.
    //
    // No branching between steps 3 and 6, no loops, no recursion, no `panic!`,
    // no `unsafe`, no allocation.
    unimplemented!("translation pass 2")
}
```

## 8. Verification obligations for the second pass

* Structural diff against §3: five calls, one `if`, one `return` per path, no other control flow.
* The mock harness of §6 cases 1–8 lands in the same commit as the body.
* Adapter review checklist: `holding` compares `locked != 0 && cpu == mycpu()`; `barrier` is a full fence that cannot be elided; `unlock` is a release-ordered 32-bit store of `0`; `restore_interrupts` is the last state change; the C shim converts `false` into the original panic.
