**Translation Brief for `acquiresleep`**

1. **Reference C behavior (from xv6)**  
   - `acquiresleep` operates on a `struct sleeplock` (not passed here—assumed to be accessed via `current_task()` or similar, but *not part of this function signature*).  
   - The function attempts to atomically acquire the sleep lock:  
     - If the lock is *already locked* → returns `0` (i.e., `None` after conversion).  
     - If *unlocked*:  
       - Reads the current process’s PID **once**.  
       - Stores the PID into the sleeplock.  
       - Marks the sleep lock as locked.  
       - Returns the PID (i.e., `Some(pid)`).  
   - Internally, C may spin on the spinlock while the sleeplock state is inconsistent, but that spinning and retry logic is handled *outside* this function (by the caller) — **this function is pure and non-blocking**.

2. **Key abstractions & contracts**  
   - `locked: bool` — *externally observed lock state* (i.e., whether the sleeplock’s internal flag is set). Reflects the C field `lk->locked`.  
     - **Must not be derived from internal state inside this function** — it is provided by the caller as a pre-check.  
   - `current_pid: impl FnOnce() -> i32` — deferred PID computation.  
     - **Must be called at most once**, only if `!locked`.  
     - C equivalent: calls `myproc()` → `-> struct proc *` → `p->pid`.  
   - Return type `Option<i32>` encodes:  
     - `None` ≡ lock was already taken → no PID needed.  
     - `Some(pid)` ≡ acquired lock, stored PID.  
   - **No side effects on success/failure beyond the callee’s responsibility**:  
     - **This function itself does *not* perform the actual locking or storing**.  
     - The *caller* (or surrounding kernel adapter) must, upon `Some(pid)`, atomically store the PID into the sleeplock and set `locked = true`.  
     - This mirrors how C `acquiresleep` works: it returns a PID that must be *recorded by the caller*, and it does *not* mutate the lock structure itself (see xv6’s `acquiresleep` in `sleeplock.c`—it returns the PID and leaves mutation up to `acquire()` or caller context).

3. **Control-flow steps**  
   1. Check `locked`.  
      - If `true` → immediately return `None`. Do *not* call `current_pid()`.  
   2. Else (`!locked`):  
      - Call `current_pid()` **once**, yielding an `i32`.  
      - Return `Some(pid)`.  
   3. The caller must then:  
      - If `Some(pid)` → perform *atomic* store of `pid` into the sleeplock and set its `locked` flag to `true`.  
      - If `None` → caller retries acquisition (e.g., via spinlock or sleep-wait).

4. **Rust signature & invariants**  
   ```rust
   pub fn acquiresleep(
       locked: bool,
       current_pid: impl FnOnce() -> i32,
   ) -> Option<i32>
   ```  
   - **No `unsafe` required** *if* the `current_pid` closure is safe and `i32` is used for PID (matches xv6).  
   - `i32` is exact width: xv6 uses `int` for PID, which is 32-bit on x86.  
   - `locked` is a *boolean* (C `int` 0/1), mapped to Rust `bool`.  
   - Ownership:  
     - `locked`: taken by value (immutably).  
     - `current_pid`: consumed once (via `impl FnOnce()`), never duplicated.  
   - Bounds/contracts:  
     - `pid` ∈ `[1, INT_MAX]` (0 is reserved, -1 for invalid), but **no validation in this function** — caller may assert or handle.  
     - Behavior undefined if `current_pid()` panics; treat as fatal.  

5. **Responsibility split**  
   - ✅ This function:  
     - Read-only check of `locked`.  
     - Decide *whether* to fetch PID.  
     - Return `Option<i32>` with PID value *if acquired*.  
   - ❌ This function:  
     - Does **not** access global state (e.g., `myproc()`).  
     - Does **not** modify the sleeplock structure.  
     - Does **not** implement spin-wait or sleep.  
   - ⚙️ Caller (kernel adapter) must:  
     - Maintain `locked` state (e.g., via atomic or exclusive access).  
     - Upon `Some(pid)`, atomically:  
       ```rust
       sleeplock.pid = pid;
       sleeplock.locked = true;
       ```  
     - Upon `None`, re-check lock state and retry (or sleep, in `sleep()`/`wakeup()` context).

6. **Edge cases & checks**  
   - If `locked == true` → must skip `current_pid()` entirely (avoid unnecessary work, e.g., `myproc()` deref).  
   - `current_pid()` may be expensive (e.g., `current_task()` lookup) — ensure `FnOnce()` prevents double-call.  
   - PID value `0` (kernel thread) or negative (error) may be valid in some kernels, but xv6 uses `pid > 0`.  
     - *No validation here* — caller may assert `pid > 0` if needed.  
   - Concurrency: `locked` must be observed under a spinlock or atomic context — *this function assumes caller has already acquired necessary synchronization*.

7. **Typed skeleton**  
```rust
pub fn acquiresleep(
    locked: bool,
    current_pid: impl FnOnce() -> i32,
) -> Option<i32> {
    // Step 1: If locked, return None immediately.
    if locked {
        return None;
    }

    // Step 2: Fetch PID once and return Some.
    let pid = current_pid();
    Some(pid)
}
```

**Next pass**: Implement the `acquire()` routine (or `spin_acquiresleep` wrapper) that:  
- Uses `acquiresleep`’s result,  
- Updates `sleeplock` atomically,  
- Handles sleep/retry when lock contention occurs.
