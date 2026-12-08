**Translation Brief: `wakeup` (xv6-style process scheduler primitive)**  
*Goal: Safely translate xv6’s `wakeup()` kernel function into Rust, preserving execution semantics and memory safety guarantees.*

---

### 1. **Control-Flow Steps (Ordered & Guaranteed)**  
1. **Acquire lock** — invoke `lock()` exactly once.  
2. **Wake processes** — invoke `wake()` exactly once (must execute *after* lock, *before* unlock).  
3. **Release lock** — invoke `unlock()` exactly once (must execute *after* wake).  
4. **No reordering or duplication** — all three callbacks are called *exactly once*, in strict order.  
5. **Exception-safety** — if any callback panics, subsequent callbacks *must not* execute (standard Rust panic semantics).  
6. **No side effects beyond contract** — Rust wrapper does not mutate state beyond invoking callbacks.

---

### 2. **Rust Signature & Types**

```rust
pub fn wakeup(
    lock: impl FnOnce(),
    wake: impl FnOnce(),
    unlock: impl FnOnce(),
);
```

- **No generics, no lifetimes, no unsafe code required in signature.**  
- All arguments are `FnOnce`, meaning each consumes its captured context and may be called *at most once*.  
- **Return type**: `()` — no result to propagate.  
- **No explicit panic handling required** — rely on Rust’s default unwinding behavior.

---

### 3. **Bounds & Ownership Rules**  
- **`lock`, `wake`, `unlock`**: Owned closures (no borrowing restrictions beyond `FnOnce`).  
- **No aliasing of arguments** — each closure is moved and consumed exactly once.  
- **No heap allocation** — `FnOnce` closures may capture arbitrarily, but no static allocation is assumed.  
- **No unsafe assumptions**: The caller must guarantee that `lock`/`unlock` form a proper critical section (e.g., `lock` does not deadlock, `unlock` is safe only after `lock`).  

---

### 4. **C Behavior to Preserve (xv6 `wakeup()`)**  
*(Context: xv6 kernel, x86, `wakeup()` is called to wake up processes waiting on a channel.)*  
- **Locking protocol**:  
  - `lock()` acquires the *process table lock* (`ptable.lock`).  
  - `unlock()` releases it.  
  - `wake()` executes the C logic: `wakeup1(channel, 1)` — walks the process table, wakes any sleeping processes waiting on `channel`.  
- **Critical section**: `wakeup1` must run *only while holding the lock*.  
- **No nested locking** — `wakeup()` does not itself perform any locking besides delegating to `lock()`/`unlock()`.  
- **No fallback behavior** — if `lock()` is not a mutex or fails to acquire, the caller is at fault (Rust does not retry or recover).

---

### 5. **Edge Cases to Check (in caller code, *not* in this function)**  
- **Deadlock risk**: If `wake()` or `unlock()` attempt to re-acquire `lock`, deadlock may occur — *caller must prevent*.  
- **Double-call**: If caller passes non-`FnOnce` or re-usable closure — impossible due to signature.  
- **Panic during `lock()`/`unlock()`**: Rust’s panic will abort unwinding — acceptable as xv6 typically does not panic. *(Note: In production kernel, `lock()`/`unlock()` must be `!UnwindSafe`, but Rust signature can’t enforce.)*  
- **Invalid `lock`/`unlock` pairing**: Rust cannot guarantee `unlock()` is called *iff* `lock()` succeeded — caller must ensure.

---

### 6. **Responsibility Split**  
| Action | Responsibility |
|--------|----------------|
| `lock()` invoked | `wakeup()` wrapper |
| `wake()` invoked after `lock()` | `wakeup()` wrapper |
| `unlock()` invoked after `wake()` | `wakeup()` wrapper |
| `wakeup1` semantics (process-waking loop) | *Caller-provided `wake()` closure* (i.e., the kernel adapter) |
| Lock correctness (no double-unlock, deadlock-free) | *Caller* (adapter) |
| Rust safety (no UB) | `wakeup()` (this function) |

---

### 7. **Typed Skeleton (Body to be filled in second pass)**  
*(Do not implement yet — use this to validate correctness before writing body.)*

```rust
pub fn wakeup(
    lock: impl FnOnce(),
    wake: impl FnOnce(),
    unlock: impl FnOnce(),
) {
    // TODO: Invoke lock, wake, unlock exactly once, in order.
    // Ensure panic safety (no cleanup needed: closures consume themselves).
}
```

**Note for second pass**:  
- Body is *exactly* three statements: `lock(); wake(); unlock();`.  
- No `drop` or `ManuallyDrop` needed — `FnOnce` guarantees execution or panic.  
- **Avoid `Drop` wrappers** — they risk calling `unlock` on panic *during* `lock()`. Stick to direct calls.

--- 

Ready for second-pass implementation upon command.
