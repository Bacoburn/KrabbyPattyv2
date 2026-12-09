**Translation Brief: `scheduler` function**

1. **Purpose & Contract**  
   - Translate a C function implementing a circular-process scheduler scan.  
   - Return the *index* (0-based) of the first `RUNNABLE` process in a contiguous slot range `[start, slots)`.  
   - Behavior must exactly match: scan forward from `start`, halt at first `RUNNABLE`, or return `None` if none found or range invalid.

2. **C Source Behavior to Preserve**  
   - Input:  
     - `start`: zero-based starting index (inclusive).  
     - `slots`: total number of slots (upper bound exclusive, i.e., scan up to `slots-1`).  
     - `state`: a function pointer/callback `int (*state)(int)` mapping index → process state (value `3` = `RUNNABLE`).  
   - Scan:  
     - Iterate `i` from `start` to `slots-1`.  
     - On first `state(i) == 3`, return `i`.  
     - If no such `i`, or `start >= slots`, return `-1` in C → map to `None` in Rust.  
   - Note: C implementation assumes `state` is *not called* after finding `RUNNABLE`.  
   - Ownership: C owns all state (including process table lock, call context); Rust function must be *pure* w.r.t. global state (i.e., only side effect is the callback).

3. **Rust Signature**  
   ```rust
   pub fn scheduler(
       start: usize,
       slots: usize,
       state: impl FnMut(usize) -> i32,
   ) -> Option<usize>
   ```

4. **Type & Bounds Details**  
   - `start: usize`  
     - Must be ≤ `slots` (if `start > slots`, immediate `None`).  
     - Valid index range: `[0, slots)` → `usize` invariants hold.  
   - `slots: usize`  
     - Upper bound (exclusive). May be `0` (range empty → `None`).  
   - `state: impl FnMut(usize) -> i32`  
     - May be called up to `slots - start` times (at most).  
     - Must be invoked *only for indices in `[start, slots)`*.  
     - Return `i32` (C `int`), must compare to `3` (no overflow concerns: C `int` ≥ 32-bit).  
   - `usize` in Rust: address-size (64-bit on x86-64, 32-bit on x86-32); for xv6 on x86, it’s safe to assume `usize` matches pointer width.  
   - No heap allocations; no panics on valid inputs (i.e., handle edge cases explicitly).

5. **Ownership & Safety Rules**  
   - Rust function is *read-only* w.r.t. external state:  
     - `state` closure is *the only* interface to process table.  
     - Must *not* capture external mutable references.  
   - `state` may be called with indices in strictly increasing order; no reordering.  
   - No side effects beyond callback invocation.  
   - `Option<usize>` semantics:  
     - `Some(i)` where `i ∈ [start, slots)` and `state(i) == 3`.  
     - `None` if no such `i`, or `start >= slots`.

6. **Edge Cases to Handle**  
   - `start >= slots` → `None` (empty range).  
   - `slots == 0` → `None`.  
   - All slots `state(i) != 3` → `None`.  
   - `state(i)` may return `RUNNABLE` (3) on first call (i.e., `start == 0` & `state(0) == 3`) → `Some(0)`.  
   - *Do not call `state` more than needed*: stop after first `RUNNABLE`.  
   - *Do not call `state` for out-of-range indices*.

7. **C ↔ Rust Responsibilities**  
   - **This Rust function**:  
     - Implements scan logic (index iteration + early exit).  
     - Invokes `state(index)` for each candidate index.  
     - Returns `Option<usize>` (no raw pointers, no C ABI).  
   - **C adapter (to be written later)**:  
     - Acquires process-table lock before calling this.  
     - Handles context switch *after* return (e.g., uses `scheduler_ret = Some(idx); ... ctxsw(...)`).  
     - Resumes scanning at `idx + 1` on next invocation (stateful loop in C, *not* part of this function).  
     - Translates `Option<usize>` to C `int` (`-1` → `None`, otherwise `idx as c_int`).

8. **Typed Skeleton**  
   ```rust
   pub fn scheduler(
       start: usize,
       slots: usize,
       mut state: impl FnMut(usize) -> i32,
   ) -> Option<usize> {
       // TODO: Handle edge cases
       // TODO: Iterate `i` from `start` to `slots - 1`
       // TODO: For each `i`, call `state(i)` and compare to `3`
       // TODO: Return `Some(i)` on first match; `None` if none found
   }
   ```

> Next: when invoked, generate the body implementing the scan per the rules above.
