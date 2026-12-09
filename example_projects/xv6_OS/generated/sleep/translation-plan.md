**Translation Brief: `sleep` Function**  
*For C-to-Rust kernel translation (xv6-style, x86-32 target)*  

---

### 1. **Purpose & Contract**  
Implement the kernel’s `sleep` helper as a Rust function with *checked preconditions*, not full sleep logic (e.g., no scheduling or waiting — those are handled by the kernel adapter). The function validates runtime assumptions and returns a success/failure flag, encoded as `bool` inside `Result`.

---

### 2. **Inputs (all `bool` ≡ `u8` in C, but Rust uses `bool`)**  
| Parameter | Type    | Meaning                                                                 |
|-----------|---------|-------------------------------------------------------------------------|
| `has_process` | `bool` | Nonzero if the calling thread has a valid process descriptor (`p != NULL`) |
| `has_lock`    | `bool` | Nonzero if the calling thread currently holds the lock (any lock)         |
| `same_lock`   | `bool` | Nonzero if the held lock is *the same* as the process-table lock          |

> **Note:** In C, these are typically passed as `int`/`char`; Rust uses `bool` for correctness and safety.

---

### 3. **Return Type & Semantics**  
- **`Err(1)`**: `has_process == false`  
  → *Even if `has_lock` is also false.*  
  → Indicates missing process context (fatal precondition).  
- **`Err(2)`**: `has_process == true && has_lock == false`  
  → Missing lock while process context exists (invalid state).  
- **`Ok(!same_lock)`**: Success path  
  → Returns `true` if `same_lock` is `false` (i.e., lock exchange *is needed*), else `false`.  
  → `!same_lock` is *boolean* negation: `!false → true`, `!true → false`.

---

### 4. **Precondition Checks (Validation Order)**  
1. If `!has_process`, immediately return `Err(1)` — do **not** check locks.  
2. Else if `!has_lock`, return `Err(2)`.  
3. Else (both true), compute result as `Ok(!same_lock)`.

---

### 5. **Ownership & Safety Rules**  
- **No heap allocations**, no I/O — pure validation + boolean logic.  
- `Result<bool, i32>`: error codes are `i32` (to match C `int` width on x86).  
- `bool` maps to `u8` on the wire (C ABI), but Rust uses native `bool` internally.  
- **No mutation of inputs** — all parameters are `const`-ish (Rust `bool` is copy + immutable by default).  
- `Err(1)` and `Err(2)` must be *exactly* those values (xv6 expects 1 and 2).

---

### 6. **Adapter Responsibilities (Kernel Framework)**  
Handled *outside* this function (by caller/adapter):  
- Acquire/release process-table lock  
- Put process to sleep (scheduler call)  
- Restore original lock on return  
- Update `proc->state`, `proc->chan`, etc.  
→ This function *only* validates state *before* sleep is initiated.

---

### 7. **Edge Cases to Preserve from C**  
- `has_process = 0, has_lock = 0` → `Err(1)` (not `Err(2)`).  
- `same_lock = true` → `Ok(false)` (no lock exchange needed).  
- `same_lock = false` → `Ok(true)` (lock exchange *is* needed).  
- All combinations of `has_process`/`has_lock` invalid unless `has_process == true`.

---

### 8. **Rust Signature (Typed Skeleton)**  
```rust
/// Precondition validation for sleep: checks process & lock state.
/// Returns Ok(true) if lock exchange is required, Ok(false) if not.
/// Returns Err(1) if no process, Err(2) if process but no lock.
pub fn sleep(
    has_process: bool,
    has_lock:    bool,
    same_lock:   bool,
) -> Result<bool, i32>
{
    // Implementation omitted — to be filled in second pass.
    // Use explicit `if` checks to preserve C ordering.
}
```

---

Let me know when you’re ready for the second pass to implement the body.
