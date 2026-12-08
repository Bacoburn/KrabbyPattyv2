**Translation Brief #1: `sys_read` (xv6 x86 → Rust, safety-first wrapper)**

1. **Control-flow Steps (strict order, short-circuiting)**  
   1. Invoke `lookup()` once.  
      - If `false`, return `None` immediately (no further calls).  
   2. Invoke `count()` once.  
      - If `None`, return `None` immediately.  
      - If `Some(n)` where `n` is any `i32`, proceed.  
   3. Invoke `check_buffer(n)` *exactly once* — **even if `n <= 0`**.  
      - `check_buffer`’s argument is the *exact* `n` from step 2 (no re-check or re-fetch).  
   4. If `check_buffer(n)` returns `true`, return `Some(n)`.  
      - Otherwise, return `None`.  

2. **Rust Signature & Semantics**  
   ```rust
   pub fn sys_read(
       lookup: impl FnOnce() -> bool,
       count: impl FnOnce() -> Option<i32>,
       check_buffer: impl FnOnce(i32) -> bool,
   ) -> Option<i32>
   ```
   - All inputs are *single-use closures* (ensured by `FnOnce`).  
   - `i32` used for compatibility with C `int` (x86 ABI).  
   - No raw pointers, no unsafe blocks in this wrapper — all safety is delegated.

3. **Integer Bounds & Validation Rules**  
   - `n` is an `i32`, matching C’s `int`.  
   - `check_buffer` receives the *raw* `n` (including `n = 0`, negative values).  
   - The caller (C side) interprets `check_buffer(n) == true` as *“n-byte buffer at user address is valid”*.  
   - No Rust-side clamping, saturating, or overflow checks — just pass-through.

4. **C Behavior to Preserve**  
   - `lookup()` ↔ `argfd(0, 0, &f) >= 0` (file descriptor 0 open and valid).  
   - `count()` ↔ `argint(2, &n)` succeeded, i.e., `n` was read from user arg stack.  
   - `check_buffer(n)` ↔ `argptr(1, &p, n)` validated buffer range for `n` bytes.  
   - On success: `fileread(f, p, n)` is *called after Rust returns `Some(n)`* (not in this function).  
   - C returns `-1` on *any* failure → Rust returns `None`.  
   - C returns `n` on success → Rust returns `Some(n)`.

5. **Edge Cases to Handle Explicitly**  
   - `lookup()` is **never** skipped, even if `count()` fails.  
   - `check_buffer(n)` is called **even when `n <= 0`** (e.g., `n = 0`, `n = -5`).  
   - If `count()` returns `Some(0)`, `check_buffer(0)` *must* be invoked.  
   - If `count()` returns `Some(-1)`, `check_buffer(-1)` *must* be invoked.  
   - `lookup()` failure must *not* trigger `count()` or `check_buffer()`.  
   - `count()` returning `None` must *not* trigger `check_buffer()`.

6. **Ownership & Responsibility Split**  
   - **Rust wrapper (`sys_read`)**:  
     - Executes the 3-step validation pipeline.  
     - Enforces call ordering and short-circuiting.  
     - Returns `Option<i32>` to reflect success/failure.  
     - No memory management, no syscall emulation — purely a *precondition checker*.  
   - **C callee (`fileread`)**:  
     - Executes *only* if Rust returns `Some(n)`.  
     - Handles actual device/file reading, kernel/user buffer copying, and I/O errors.  
     - Must treat `n` as trustable (Rust already validated bounds via `check_buffer`).

7. **Typed Skeleton (body to be filled in second pass)**  
   ```rust
   pub fn sys_read(
       lookup: impl FnOnce() -> bool,
       count: impl FnOnce() -> Option<i32>,
       check_buffer: impl FnOnce(i32) -> bool,
   ) -> Option<i32> {
       // Step 1: validate file descriptor via lookup()
       if !lookup() {
           return None;
       }

       // Step 2: extract count (user-provided n)
       let n = count()?;

       // Step 3: validate buffer for n bytes — call *exactly once*
       if !check_buffer(n) {
           return None;
       }

       // Step 4: pass n to caller for actual I/O
       Some(n)
   }
   ```
