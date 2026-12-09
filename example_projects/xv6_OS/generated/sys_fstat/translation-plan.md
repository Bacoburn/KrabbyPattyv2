**Translation Brief #1: `sys_fstat`**

1. **Control-flow steps (exact sequence):**  
   1. Invoke `lookup()` *first*.  
   2. If `lookup()` returns `false`, **skip** `check_buffer` entirely and return `false`.  
   3. If `lookup()` returns `true`, then invoke `check_buffer(stat_size)` *exactly once* and return its result.  

2. **Rust signature & contracts:**  
   ```rust
   pub fn sys_fstat(
       stat_size: i32,
       lookup: impl FnOnce() -> bool,
       check_buffer: impl FnOnce(i32) -> bool,
   ) -> bool
   ```
   - `stat_size`: signed 32-bit integer, passed directly from C (`argptr`’s `sizeof(*st)` value).  
   - `lookup`: a one-shot closure returning `bool`. Represents *success* of file descriptor lookup & buffer address validation — maps to `argfd`/`argptr` success check in C.  
   - `check_buffer(stat_size: i32)`: a one-shot closure returning `bool`. Represents *validation of the user buffer size*, not content. In xv6, `argptr` validates buffer accessibility and *size ≥ required*. Here, `stat_size` is the *exact* `sizeof(struct stat)` known to C.  
   - Return `bool`: `true` on success (buffer valid & filled), `false` on failure (no crash, no panic). Mirrors C’s `return -1` (→ `false`) / `return filestat(...)` (→ `0` on success → `true`).  

3. **Integer & safety constraints:**  
   - `i32` used for C ABI compatibility (x86 `int` is 32-bit).  
   - No unsafe code needed *in this function* — closures must be `FnOnce` and safe; responsibility for memory safety resides in the *caller* (kernel adapter).  
   - Ownership: closures are consumed once (via `FnOnce`), matching C’s one-time evaluation.  
   - Bounds: `stat_size` is the *exact size expected by C* (`sizeof(struct stat)`). `check_buffer` must verify buffer meets this size; the kernel adapter (not this function) ensures buffer pointer validity.  

4. **C behavior to preserve:**  
   - Short-circuit on failed `argfd`/`argptr` (i.e., `lookup() == false`).  
   - `filestat(...)` is called *only* when both `argfd` and `argptr` succeed. In the Rust abstraction, this is delegated to `check_buffer`, which may internally trigger the actual `filestat` call.  
   - No partial writes or side effects on failure — the kernel adapter (e.g., `check_buffer`) handles actual user buffer filling *only on success*.  

5. **Edge cases to check (in `check_buffer` closure, *not* in this function):**  
   - `stat_size <= 0`: should cause `check_buffer` to return `false`.  
   - Buffer not page-aligned or unmapped: handled by caller (kernel adapter), but `check_buffer` may verify via `uaccess` or similar.  
   - Concurrent access: not this function’s concern (xv6 is single-threaded at syscall level).  

6. **Responsibility split:**  
   - **This function (`sys_fstat`)**: pure control flow and validation sequencing. *No memory access*.  
   - **Kernel adapter (caller)**:  
     - Supplies `stat_size` (actual `sizeof(struct stat)` at runtime).  
     - Implements `lookup` to perform `argfd`/`argptr` and return `true` iff both succeed.  
     - Implements `check_buffer` to *validate buffer size* and, if valid, call `filestat` to populate user buffer and return `true`; otherwise `false`.  

---

**Typed skeleton (body to be filled in second pass):**

```rust
pub fn sys_fstat(
    stat_size: i32,
    lookup: impl FnOnce() -> bool,
    check_buffer: impl FnOnce(i32) -> bool,
) -> bool {
    // TODO: Implement control flow per brief.
}
```
