**Translation Brief #1: `consolewrite`**

1. **Purpose & Contract**  
   Reproduce the behavior of the xv6 kernel’s `consolewrite()` function in safe Rust, abstracting away low-level concurrency (e.g., inode/console locks are *not* handled by this function). The caller is responsible for ensuring mutual exclusion.

2. **Input Parameters**  
   - `count: i32`: Number of bytes to process. Nonpositive ⇒ no action.  
   - `read: impl FnMut(usize) -> u8`: Function to fetch the *next* byte. Indexes are 0 … count−1 (if count > 0). Must be called *exactly once per index*, in ascending order.  
   - `emit: impl FnMut(i32)`: Function to emit a byte. Called *before* the next `read` for that position (i.e., emit byte *i* prior to reading byte *i+1*). Parameter is the byte value cast from `u8` to `i32`.  

3. **Return Value**  
   - Returns the *original* `count` value as `i32`, unchanged.  
   - No error cases are defined (C version returns `n` or error; here we assume well-formed inputs and caller-enforced invariants).

4. **Bounds & Safety Rules**  
   - If `count > 0`, `read` must be called with indices in `[0usize, (count as usize) - 1]`.  
   - `emit` must be called exactly `count` times, once per byte, before advancing to the next read (i.e., *before* each subsequent `read`, including before the first read if we consider the first byte as needing to be emitted *first*).  
     - **Key C behavior preserved**:  
       ```c
       for (i = 0; i < n; i++) {
         c = read(...);   // Note: in xv6, read writes *into* `buf[i]`
         consputc(c);     // emit
       }
       ```
       In our abstraction, `emit(c)` happens *before* the next `read(i+1)`, but `read(i)` must be called *before* `emit(c_i)`.  
       → **Reconcile**: We interpret the C loop as:  
       `emit(read(0))`, `emit(read(1))`, …, `emit(read(count-1))`.  
       Thus, `read(i)` is called *immediately before* `emit(c_i)` for each *i*.  
   - Therefore, the loop order is:  
     ```
     for i in 0..count_usize:
         c = read(i)          // i: usize, 0 <= i < count_usize
         emit(c as i32)       // cast u8 → i32 (zero-extended, safe)
     ```

5. **Nonpositive Count Handling**  
   - If `count <= 0`, *neither* `read` nor `emit` is invoked. Return `count`.

6. **Integer Widths & Types**  
   - `count: i32`  
   - `read(usize) -> u8`  
   - `emit(i32)` (byte values 0–255 cast to `i32`, no sign-extension concerns)  
   - Internal indexing: use `usize` for indices.

7. **Ownership & Lifetimes**  
   - `read` and `emit` are *call-by-mutation* closures. Ownership passes fully into `consolewrite`.  
   - No heap allocations; all state managed via closure captures.

8. **Edge Cases to Check (by caller or adapter)**  
   - `count = 0`: skip everything, return `0`.  
   - `count < 0`: same as `0` (treat as no work).  
   - `read` or `emit` panicking: not handled—propagate panic (per Rust unwinding rules).  
   - `read` returning non-`u8`-sized value: impossible (signature guarantees `u8`).  
   - Out-of-range `count` (e.g., `count > isize::MAX as i32`): caller must ensure `count as usize` is representable (xv6 kernel assumption: `count` small, typically ≤ buffer size). We accept the cast.

9. **Adapter Responsibilities**  
   - The *adapter layer* (not this function) must:  
     - Acquire/release console/inode locks around calls to `consolewrite`.  
     - Provide a `read` closure that fetches from a buffer or device.  
     - Provide an `emit` closure that drives a console/UART driver.  

10. **Generated Function Responsibilities**  
    - Enforce control flow described above.  
    - No extra allocations.  
    - No UB: safe Rust only.

---

**Typed Skeleton (for second request)**

```rust
pub fn consolewrite(
    count: i32,
    mut read: impl FnMut(usize) -> u8,
    mut emit: impl FnMut(i32),
) -> i32 {
    // Your implementation here
}
```
