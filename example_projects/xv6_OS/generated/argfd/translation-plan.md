**Translation Brief for `argfd` (xv6 x86 → Rust)**  
*Numbered Steps for Controlled C-to-Rust Synthesis*  

---

**1. Function Signature & Contract**  
- **Rust signature**:  
  ```rust
  pub fn argfd(
      fd: i32,
      slots: usize,
      occupied: impl FnOnce(usize) -> bool,
  ) -> Option<usize>
  ```
- **Behavior**:  
  - `fd` is the *file descriptor index* (C `int`, 32-bit signed).  
  - `slots` is `NOFILE` (max allowed fd), encoded as `usize` (platform word size).  
  - `occupied` is a callback that checks whether `proc.ofile[fd] != NULL`.  
    - Called *at most once* with `fd as usize`.  
    - Returns `true` if slot is occupied (non-NULL), `false` otherwise.  
  - **Return semantics**:  
    - `None` if `fd < 0` or `fd as usize >= slots`.  
    - Otherwise, `Some(fd as usize)` *iff* `occupied(fd as usize)` returns `true`.  
    - If `occupied(...)` returns `false`, returns `None`.  
  - **No side effects** (unlike C’s pointer-writes). The caller is responsible for reading `fd`/`f` after successful check.

---

**2. Control-Flow Steps**  
1. **Validate `fd` bounds**  
   - If `fd < 0` → `return None`.  
   - If `fd as usize >= slots` → `return None`.  
2. **Call `occupied(fd as usize)` exactly once**  
   - Pass `fd as usize` (safe cast, since `fd >= 0` and `< slots ≤ usize::MAX`).  
   - Use the result `bool` to determine return.  
3. **Return**  
   - `Some(fd as usize)` if `occupied(...)` → `true`.  
   - `None` otherwise.

> ⚠️ **Key deviations from C**:  
> - No pointer writes (`pfd`, `pf`). Outputs are returned via `Option<usize>`.  
> - No explicit `proc->ofile` lookup — that’s delegated to `occupied`.  
> - `argint()` handling is *outside scope* (handled by kernel adapter).  
> - No `-1` error code — Rust idiomatic `Option`.

---

**3. Integer Types & Bounds**  
- `fd: i32` — matches C `int`.  
- `slots: usize` — `usize` (not `i32`), as `NOFILE` is `#define NOFILE 16` or similar, but size-agnostic.  
- `fd as usize` — **safe cast** because:  
  - `fd < 0` caught first.  
  - `fd as usize < slots ≤ usize::MAX` (via second check).  
- No overflow/underflow risk.

---

**4. Ownership & Borrowing Rules**  
- `occupied` is `impl FnOnce(usize) -> bool` (consumed, called once).  
- No mutable state in `argfd` — pure logic.  
- `occupied` **must not panic or allocate** (assumed from xv6 context), but Rust type doesn’t enforce.  
- `Option<usize>` is owned, no borrowing involved.

---

**5. Edge Cases to Check**  
- `fd = -1` → return `None`.  
- `fd = slots - 1` → valid index; call `occupied`.  
- `fd = slots` → out-of-bounds; return `None`.  
- `fd = slots + 1000` → out-of-bounds; return `None`.  
- `occupied` returns `false` → return `None`.  
- `occupied` returns `true` → return `Some(fd as usize)`.  
- `slots = 0` → any `fd ≥ 0` fails second check → `None`.  
- `fd = i32::MIN` → `< 0` → `None`.

---

**6. Responsibilities**  
| Responsibility | Handled by... |  
|----------------|---------------|  
| Parse syscall arg → `fd: i32` | **Kernel adapter** (C’s `argint()`) |  
| Validate `fd < 0` / `fd >= slots` | **Generated `argfd`** |  
| Lookup `proc.ofile[fd]` (e.g., check non-NULL) | **`occupied` callback** |  
| Return `Option<usize>` with fd if valid & occupied | **Generated `argfd`** |  
| Write outputs to `*pfd`/`*pf` | **Not applicable** (removed in Rust contract) |  

---

**Typed Skeleton (Body Omitted)**  
```rust
pub fn argfd(
    fd: i32,
    slots: usize,
    occupied: impl FnOnce(usize) -> bool,
) -> Option<usize> {
    // TODO: Bounds check first
    // TODO: Call `occupied` exactly once if in-range
    // TODO: Return `Some(idx)` or `None`
    unimplemented!()
}
```
