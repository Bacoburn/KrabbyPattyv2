**Translation Brief #1: `yield_cpu` — Small C-to-Rust Kernel Kernel Adapter**

---

**Reference C Behavior (xv6-like semantics)**  
1. Acquire the kernel lock (e.g., `aclock()`), held across the entire operation.  
2. Mark the current process as `RUNNABLE`.  
3. Call `schedule()`, which:  
   - Selects another runnable process,  
   - Saves current context,  
   - Restores and switches to the new process’s context (if any),  
   - Returns *only when this process is resumed later*.  
4. Upon return from `schedule()`, release the kernel lock (e.g., `release()`).  

Key guarantees:  
- `lock()` and `unlock()` bracket the entire critical section.  
- `runnable()` sets current process state to runnable — may be a no-op if `schedule()` does it implicitly.  
- `schedule()` is allowed to *never return* (e.g., if process exits), but in `yield_cpu` it always returns (context switches away then back).  
- The *caller of `yield_cpu`* must ensure no stack aliasing or unsafe aliasing across the context switch.  

---

**Rust Signature**  
```rust
pub fn yield_cpu(
    lock: impl FnOnce(),
    runnable: impl FnOnce(),
    schedule: impl FnOnce(),
    unlock: impl FnOnce(),
)
```
- All arguments are `FnOnce()` — they may consume captured state, but are called *exactly once*, in order.  
- **No panics allowed** inside callbacks (kernel invariant). We assume `schedule` never unwinds (it longjmps/switches).  
- `schedule()` may perform a context switch and *return later* (on resumption). After `schedule()` returns, execution continues *in the same logical thread* (i.e., same stack frame, but after a context switch).

---

**Execution Flow (Control-Flow Steps)**  
1. **Acquire Lock**  
   - Call `lock()`.  
   - After this, kernel lock is held. No other code may acquire it concurrently.  

2. **Mark Process Runnable**  
   - Call `runnable()`.  
   - *Side effect:* Updates current process state (e.g., `p->state = RUNNABLE`).  
   - **Assumption:** `runnable()` may be implemented using raw pointer mutation (to `&mut Pcb`), but *ownership* is handled externally. Rust must not assume ownership transfer.  

3. **Switch CPU to Another Process**  
   - Call `schedule()`.  
   - **Behavior to preserve:**  
     - Context switch occurs *during* `schedule()`.  
     - Control resumes in this function *after the scheduler re-runs this process*, i.e., `schedule()` returns *later*.  
     - `schedule()` must not panic — it must never unwind.  
   - **Edge cases:**  
     - If no other process is runnable, `schedule()` must loop until one becomes runnable (xv6 behavior).  
     - Return from `schedule()` implies:  
       - Current process is *again* running (state restored),  
       - Lock is *still held* (no release in `schedule()`),  
       - No races occurred (interrupts may be disabled).  

4. **Release Lock**  
   - Call `unlock()`.  
   - Must occur *after* `schedule()` returns.  
   - Re-enables concurrent kernel access (e.g., re-enables interrupts, releases spinlock).  

---

**Integer Widths & Constraints**  
- All platform addresses (`uint`, `uchar*`, `struct proc*`) are `usize`/`*mut`/`*const` in Rust.  
- Process states are `u32` (e.g., `UNUSED=0`, `EMBRYO=1`, `SLEEPING=2`, `RUNNABLE=3`, `RUNNING=4`, `ZOMBIE=5`).  
- No signed integers used for state or addresses.  

**Bounds & Safety**  
- `schedule()` must be `unsafe`-equivalent at call site — *caller guarantees correctness of context switch*.  
- Rust must not assume memory safety inside `schedule()` — it is low-level assembly or `unsafe` code.  
- **No Rust borrowing rules apply across `schedule()` calls** — e.g., mutable borrows cannot be held into `schedule()`.  
   → Therefore, `lock`, `runnable`, `schedule`, and `unlock` must be *fully captured before* `yield_cpu` starts executing them (i.e., no mutable borrows into callbacks).  

**Ownership Rules**  
- All callbacks are consumed once; no re-use.  
- `yield_cpu` itself is `pub unsafe` *in spirit* (though not explicitly marked), but the signature hides unsafe via `impl FnOnce()`.  
   → To be explicit: callers must ensure `lock`/`unlock` form a proper RAII pair, and `schedule` never panics.  
   → In final implementation, `yield_cpu` itself should be `pub unsafe`.  

---

**Responsibilities Split**  
| Component             | Responsibility                                                                 |
|----------------------|--------------------------------------------------------------------------------|
| **`yield_cpu` (Rust adapter)** | - Call callbacks in correct order<br>- Enforce order, not duplication<br>- Preserve kernel lock held across `schedule()` |
| **`lock`**           | - Acquire kernel lock (spinlock) *before* `runnable()`<br>- Must not panic (unwind) |
| **`runnable()`**     | - Update current process state to `RUNNABLE`<br>- May not need to be `unsafe` if access via raw ptr, but *caller* ensures no aliasing |
| **`schedule()`**     | - Perform full context switch (save current, restore next)<br>- Resume *this* caller on re-schedule<br>- Must not return until process is resumed<br>- Must preserve kernel lock held |
| **`unlock()`**       | - Release kernel lock *after* `schedule()` returns<br>- May re-enable interrupts |

---

**Typed Skeleton (for second pass)**  
```rust
pub fn yield_cpu(
    lock: impl FnOnce(),
    runnable: impl FnOnce(),
    schedule: impl FnOnce(),
    unlock: impl FnOnce(),
) {
    // TODO: Call in order: lock → runnable → schedule → unlock
    // Ensure `schedule` returns before `unlock`.
    // No panics allowed in callbacks.
}
```

> **Note for second pass:** Insert callback invocations, add `#[inline(never)]` if necessary to avoid stack clobbering, and add `debug_assert!`s only after confirming they don’t interfere with scheduling (e.g., no `print!`/`panic!`).
