**Translation Brief for `sys_write` (xv6 x86 C → Rust)**  
*Target: Small, safe, contract-preserving Rust wrapper over unsafe kernel primitives.*

---

### 1. **Overall Contract & Purpose**  
- Preserve the semantics of xv6 `sys_write`:  
  - Validate syscall arguments *before* calling the underlying C `filewrite`.  
  - Return `-1` on any failure (invalid fd, negative/invalid count, bad buffer address); otherwise return the byte count `n`.  
  - In Rust, *no C-side side effects occur*—validation and control flow must be entirely simulated *before* returning `Some(n)`.  

- **Rust function signature**:  
  ```rust
  pub fn sys_write(
      lookup: impl FnOnce() -> bool,   // simulates argfd(0, 0, &f) < 0 ? false : true
      count: impl FnOnce() -> Option<i32>, // simulates argint(2, &n); None ⇒ failure
      check_buffer: impl FnOnce(i32) -> bool, // simulates argptr(1, &p, n) < 0 ? false : true
  ) -> Option<i32>
  ```

---

### 2. **Control-Flow Steps**  
1. **Call `lookup()` first**  
   - If `lookup()` returns `false` → abort with `None`.  
   - *Rationale*: Simulates `argfd(0, 0, &f) < 0` (fd 0 invalid or not writable).  

2. **Call `count()` second**  
   - If `count()` returns `None` → abort with `None`.  
   - *Rationale*: Simulates `argint(2, &n) < 0` (non-numeric or pointer error).  
   - If `Some(n)`, proceed with `n` (note: `n` is `i32`, signed, but *must* be treated as *non-negative* for buffer checks).  

3. **Call `check_buffer(n)` exactly once, *regardless* of `n`'s sign or zero**  
   - Even if `n ≤ 0`, call `check_buffer(n)` once.  
   - If `check_buffer(n)` returns `false` → abort with `None`.  
   - *Rationale*: Simulates `argptr(1, &p, n)`; xv6 checks user address validity *even for zero-length writes*.  

4. **On success (i.e., `check_buffer(n)` returns `true`)**  
   - Return `Some(n)`.  
   - *Caveat*: The Rust function **does not** call `filewrite`; that’s the C caller’s responsibility *after* Rust returns `Some(n)`.  

---

### 3. **Integer & Safety Constraints**  
- **All `i32` are signed 32-bit integers** (x86 convention).  
- **`n` is *conceptually* non-negative** in valid use, but:  
  - Must *not* assume `n ≥ 0` before `check_buffer` (C `argint` returns `-1` on error; Rust `count()` returns `None` in that case, so `Some(n)` implies no error, but `n` could still be negative *if* `argint` returns a negative value on success—xv6 does *not*, so we assume `n ≥ 0` in practice, but Rust logic must *not* rely on that until `check_buffer` is called).  
- **No bounds overflow checks needed** for `n` itself (C code assumes `argint` clamps to 32-bit range; Rust does no further arithmetic on `n`).  
- **No ownership transfer**: All closures are `FnOnce()` and consume their inputs. Rust guarantees single-use, but *no heap allocation* in the function body.  

---

### 4. **Edge Cases to Check**  
| Case                          | Behavior                                  | Reason                                                                 |
|-------------------------------|-------------------------------------------|------------------------------------------------------------------------|
| `lookup()` → `false`          | `None` (early return)                    | Invalid file descriptor.                                               |
| `count()` → `None`            | `None`                                   | Invalid `n` argument.                                                  |
| `count()` → `Some(0)`         | `check_buffer(0)` called *once*; return `Some(0)` if accepted. | xv6 allows zero-length writes (no-op but valid).                      |
| `count()` → `Some(-1)`        | `check_buffer(-1)` called *once*; likely `false` → `None`.   | xv6’s `argptr` rejects negative byte counts; Rust must not special-case. |
| `count()` → `Some(100)`       | `check_buffer(100)` called; return `Some(100)` if accepted. | Normal case.                                                           |
| `check_buffer` panics         | Propagated (Rust must *not* catch)        | Panic ≠ validation failure; treat as kernel bug.                      |

---

### 5. **Responsibility Split**  
| Action                             | Handled by Rust? | Handled by C after Rust? |
|------------------------------------|------------------|--------------------------|
| Validate fd `0` (via `lookup`)    | ✅ (via closure) | —                        |
| Validate `n` as integer (via `count`) | ✅ (via closure) | —                        |
| Validate user buffer address (via `check_buffer`) | ✅ (via closure) | — |
| Call `filewrite(f, p, n)`          | ❌               | ✅ (C caller)            |
| Handle `-1` return value           | ❌ (Rust returns `None`; C interprets as `-1`) | ✅ |

---

### 6. **Typed Skeleton (Body to be filled in second pass)**  
```rust
pub fn sys_write(
    lookup: impl FnOnce() -> bool,
    count: impl FnOnce() -> Option<i32>,
    check_buffer: impl FnOnce(i32) -> bool,
) -> Option<i32> {
    // 1. Check file descriptor
    // 2. Get count
    // 3. Check buffer (exactly once, even for n <= 0)
    // 4. Return Some(n) iff all checks pass
}
```

--- 

*Ready for second-pass implementation.*
