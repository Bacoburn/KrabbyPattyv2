**Translation Brief #1: `wakeup1`**

1. **Goal**: Translate the behavior of xv6’s `wakeup1` (a C kernel function) into a safe Rust function with user-provided callbacks. Preserve the *exact* semantics, especially iteration order, callback invocations, and edge-case handling.

2. **C Reference Behavior** (xv6-style):
   - `wakeup1` iterates over a table of *slots* (e.g., process or channel slots), from index `0` up to (but not including) `slots`.
   - For each index `i`, it calls `sleeping_here(i)` (a predicate returning `int`/`bool`).
   - If `sleeping_here(i)` returns non-zero (true), it calls `wake(i)` once.
   - If `slots == 0`, the loop body is never executed — no callbacks are invoked.
   - The function assumes the caller holds a lock (e.g., `ptable.lock` in xv6); no locking is done here.

3. **Rust Signature & Contract**:
   ```rust
   pub fn wakeup1(
       slots: usize,
       mut sleeping_here: impl FnMut(usize) -> bool,
       mut wake: impl FnMut(usize),
   );
   ```
   - `slots`: `usize` (C `int`/`NOREQ` -> `usize` for array indexing; safe as non-negative).
   - `sleeping_here`: callback takes `usize`, returns `bool`.
   - `wake`: callback takes `usize`, returns `()`.

4. **Control-Flow Steps**:
   - **Step 0**: *Input validation*:
     - If `slots == 0`, return immediately — no callbacks invoked.
   - **Step 1**: *Iteration loop*:
     - For `i` in `0..slots` (strictly ascending, inclusive `0`, exclusive `slots`):
       - **Step 1a**: Call `sleeping_here(i)` exactly once.
       - **Step 1b**: If `sleeping_here(i)` returns `true`, then:
         - Call `wake(i)` exactly once.
   - **Step 2**: *Exit*: Function returns after loop completes.

5. **Integer & Bounds Rules**:
   - `usize` used for indices (matches C `int` indexing semantics in xv6 for small tables, assuming no >4G slots — but Rust `usize` safely caps at platform max).
   - Loop range `0..slots` ensures:
     - No out-of-bounds: `i < slots`.
     - No duplicate calls: each `i` visited exactly once.
     - No undefined behavior if `slots == usize::MAX`: loop runs once per iteration (but realistic limits apply).

6. **Ownership & Safety Rules**:
   - `sleeping_here` and `wake` are mutable references (`impl FnMut`) to allow capturing interior mutability if needed (common in callbacks).
   - Callbacks may not panic across FFI boundaries — assume caller guarantees safety or wraps in `catch_unwind`. *This function does not handle panics*.
   - No allocation, no system calls, no side effects beyond callbacks.
   - Locking semantics are preserved: caller owns the critical section.

7. **Edge Cases & Checks**:
   - `slots == 0` → zero iterations, no callbacks.
   - `sleeping_here(i)` returning `true` must *immediately* trigger `wake(i)` — no lookahead or buffering.
   - If `sleeping_here(i)` returns `false`, `wake(i)` is *not* called.
   - `sleeping_here` or `wake` may mutate captured state (hence `FnMut`).
   - If `slots` is large (e.g., `usize::MAX`), loop is still defined (the compiler may warn or optimize), but *practically* xv6 tables are small (≤ ~100 entries) — not our job to enforce, only to implement correctly.

8. **Separation of Responsibilities**:
   - ✅ *This function*:
     - Implements iteration and callback invocation order.
     - Validates `slots == 0` short-circuit.
     - Ensures exact 1:1 callback usage per spec.
   - ❌ *Not this function*:
     - acquiring/releasing locks (C’s `pushcli/popcli` or `acquire/release` remain with caller).
     - determining *which* processes/channels are sleeping — that’s `sleeping_here`’s job.
     - performing actual wake-up (e.g., unblocking scheduler) — that’s `wake`’s job.
     - error handling (panics in callbacks remain uncaught here).

9. **Typed Skeleton (to be filled in second pass)**:
   ```rust
   pub fn wakeup1(
       slots: usize,
       mut sleeping_here: impl FnMut(usize) -> bool,
       mut wake: impl FnMut(usize),
   ) {
       // TODO: Handle zero slots
       // TODO: Iterate 0..slots, invoke callbacks per spec
   }
   ```
