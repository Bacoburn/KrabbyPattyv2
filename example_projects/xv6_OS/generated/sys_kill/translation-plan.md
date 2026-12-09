**Translation Brief #1: sys_kill (xv6 x86 kernel → Rust)**  
*Target: Minimal, safe, but low-level Rust binding for xv6’s `sys_kill` syscall.*

---

### 1. **Reference C behavior (xv6 `sys_kill`)**  
```c
// sysproc.c (simplified)
int sys_kill(void) {
    int pid, sig;
    struct proc *p;

    if (argint(0, &pid) < 0 || argint(1, &sig) < 0)
        return -1;
    if ((p = pid2proc(pid)) == 0)
        return -1;
    release(&ptable.lock);
    kfree(p->kstack);
    p->kstack = 0;
    freeproc(p);
    p->state = ZOMBIE;
    wakeup(&ptable);
    return 0;  // success
}
```
*However, per your contract, we **do not** implement process lookup/teardown here.*  
We are only modeling the *syscall argument extraction and dispatch layer*.

---

### 2. **Contract Formalized**
- **Inputs (via closures):**  
  - `pid: impl FnOnce() -> Option<i32>` — *Lazy fetch* of PID (e.g., `|| argint(0, &pid)`).  
  - `kill: impl FnOnce(i32) -> i32` — *Callable handler* (e.g., `|p| sys_kill_c(p, /*sig=KILL*/9)`).

- **Semantics (must match C):**  
  | Input `pid()`       | Action                                          | Return       |
  |---------------------|-------------------------------------------------|--------------|
  | `None`              | Skip `kill`; return `-1` (no side effects)     | `-1`         |
  | `Some(p)` (any `i32`, including ≤0) | Call `kill(p)` once, return its result        | `kill(p)`    |

- **Edge cases handled in Rust:**  
  - Zero or negative PIDs are *accepted* — *not* validated in Rust.  
  - `kill` closure is **not called** if `pid()` yields `None`.  
  - `pid()` and `kill` are each called **at most once**.

- **Safety & Ownership:**  
  - No heap allocation, no panics.  
  - `i32` (32-bit signed) used throughout — matches `int` in 32-bit xv6.  
  - Closures are `FnOnce()` to enforce single-use semantics.

- **Responsibilities:**  
  - ✅ **Generated function** (`sys_kill`) handles:  
    - Control flow, closure invocation, `None` early exit.  
    - Return value propagation.  
  - ❌ **C adapter** (caller of `sys_kill`) must handle:  
    - Real `argint()`/`argpid()` extraction into `Option<i32>`.  
    - Actual signal delivery, process table locking, `proc` lookup, `killed()` checks, etc.

---

### 3. **Typed Skeleton (Rust)**  
```rust
pub fn sys_kill(
    pid: impl FnOnce() -> Option<i32>,
    kill: impl FnOnce(i32) -> i32,
) -> i32 {
    // [Your implementation here]
}
```

#### Implementation skeleton notes:
- Use `match` on `pid()` to handle `None`/`Some`.
- In `Some(p)` branch, pass `p` directly (no conversion) to `kill`.
- Return `-1` for `None`; return `kill(p)` for `Some`.
- **No error handling**, assertions, or logging — pure control-flow translation.

---

### 4. **Validation Checklist**  
- [x] `pid()` called exactly once  
- [x] `kill` called exactly once *iff* `pid()` returns `Some(_)`  
- [x] Returns `-1` on `None`, else returns `kill`’s result  
- [x] `i32` types preserved; C semantics for negative/zero PID respected  
- [x] Zero overhead: no `Box`, no `Vec`, no allocation  
- [x] C-side `kill()` must handle all process-state logic (xv6’s `kill` syscall does this).

---

Ready for **second pass**: implement the body of `sys_kill` per the above contract.
