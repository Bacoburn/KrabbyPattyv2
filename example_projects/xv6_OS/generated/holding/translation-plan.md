**Translation Brief #1: `holding` Function (xv6 Locking Primitive)**

1. **Control-Flow Steps**
   - [1] Receive inputs: `locked: bool`, `current_owner: impl FnOnce() -> bool`.
   - [2] If `locked == false`, short-circuit: return `false` *without* invoking `current_owner`.
   - [3] Otherwise (`locked == true`):
     - [3a] Invoke `current_owner()` exactly once.
     - [3b] Return the `bool` result produced by `current_owner()`.

2. **Rust Signature & Contracts**
   - `pub fn holding(locked: bool, current_owner: impl FnOnce() -> bool) -> bool`
   - **Return type**: `bool`
   - **Input invariants**:
     - `locked` reflects whether the lock is *asserted as held* (not necessarily *actually* held — per xv6 semantics, it's a snapshot of `lk->locked`).
     - `current_owner` is a closure that encapsulates the hardware-specific check: it compares the lock’s recorded owner field with the current CPU ID (typically via `cpuid()`). It must be side-effect-free and safe to call only once.
   - **Lifetimes/ownership**: `current_owner` is consumed (`FnOnce`), no borrowing across calls.

3. **C Behavior to Preserve (xv6 `holding()` in `spinlock.c`)**
   ```c
   int holding(struct spinlock *lk) {
     int r;
     struct cpu *c = mycpu();
     r = (lk->locked && lk->cpu == c);
     return r;
   }
   ```
   - In xv6, this is called *with interrupts disabled* (per caller context). The function itself does *not* disable/restore interrupts — that’s handled by the *caller*.
   - The check is exact: `locked && cpu_match`. No races: called only from critical sections.

4. **Bounds, Widths, and Types**
   - `locked`: `bool` (Rust `bool`, i.e., 0 or 1, 1-byte).
   - `current_owner`: closure returning `bool`.
   - **No integer widths exposed** at the interface — but internally, `current_owner` must be built on `u32` or `usize`-sized CPU IDs (implementation detail not in signature).
   - The closure *must not* allocate, panic, or perform I/O — only pointer comparisons or `cpuid()`.

5. **Edge Cases to Handle (in caller, *not* in this function)**
   - `current_owner` may be called only when `locked == true`. The *caller* must ensure the closure is valid under that condition.
   - If `current_owner` panics, the panic propagates (standard Rust). *Do not* wrap in `catch_unwind` — panics indicate kernelBUGs.
   - If `current_owner` is called when `locked == false`, it’s a *caller bug* — not this function’s responsibility to guard.

6. **Responsibility Split**
   - ✅ **In this function (`holding`)**:
     - Conditional execution: skip closure if `!locked`.
     - Exactly one call to closure if `locked`.
     - Return closure’s result.
   - ❌ **Not this function’s responsibility**:
     - Ensuring `current_owner` returns `true` only when CPU ID matches recorded owner.
     - Disabling/restoring interrupts (handled by caller — xv6 ensures this).
     - Validating `locked` against hardware state (it’s a *stale snapshot* per xv6 design).

7. **Typed Skeleton (Body Omitted for Second Pass)**
   ```rust
   pub fn holding(locked: bool, current_owner: impl FnOnce() -> bool) -> bool {
       // TODO: implement control flow per brief
   }
   ```

> Ready for second pass: implement the body using the above contract.
