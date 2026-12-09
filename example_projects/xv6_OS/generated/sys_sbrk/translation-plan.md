**Translation Brief for `sys_sbrk` — C-to-Rust Kernel Adapter**

1. **Control-flow steps (in order)**  
   1. Invoke `delta()` exactly once.  
   2. If `delta()` returns `None`, skip all other calls and return `-1` immediately.  
   3. Else, invoke `current()` exactly once (to capture the *current* program break).  
   4. Then invoke `resize(current_break + delta)` exactly once, where `delta` is the unwrapped value from step 1 (type `i32`, *unchanged*).  
   5. If `resize` returns `false`, return `-1`.  
   6. If `resize` returns `true`, return the old break value (from `current()`) cast to `i32`, preserving the full 32-bit value (i.e., sign-extend from `u32` to `i32` *as unsigned value*, per C’s behavior: `(int32_t)(uint32_t)old_break`).  
   7. No other function is called more than once. All side effects occur *only* in the order above.

2. **Signature & generics**  
   ```rust
   pub fn sys_sbrk(
       delta: impl FnOnce() -> Option<i32>,
       current: impl FnOnce() -> u32,
       resize: impl FnOnce(i32) -> bool,
   ) -> i32
   ```

3. **Integer semantics & bounds**  
   - `i32`: Standard Rust signed 32-bit integer.  
   - `u32`: Standard Rust unsigned 32-bit integer (used for *address*, including `0` and values ≥ `0x8000_0000`).  
   - **Crucial**: The `current()` return `u32` may represent an address ≥ `0x8000_0000`, which when reinterpreted as `i32` must yield the *same bit pattern* (i.e., use `as i32`, which in Rust is *sign*-extension—but for `u32` → `i32`, this is *not* the same as C’s `(int32_t)(uint32_t)` which is *truncation + reinterpret*).  
     ✅ **Fix**: Use `old_break as i32` is *incorrect* for `u32 > 0x7FFF_FFFF`.  
     Instead, use `i32::try_from(old_break).ok().unwrap_or_else(|| old_break as i32)` is *not* needed—C explicitly allows the cast (it’s defined modulo 2³²).  
     → **Correct Rust**: `old_break as i32` *does* preserve the 32-bit bit pattern *by language guarantee* for `u32` → `i32` *only if* compiled for 32-bit target or via `transmute`.  
     But: **Rust’s `u32 as i32` is *unspecified* for values > `i32::MAX`**.  
     → **Requirement**: Preserve *exact bit pattern*, like C.  
     ✅ **Fix**: Use `old_break as i32` is *unsafe* for portability.  
     ✅ **Safe & faithful**:  
     ```rust
     let old_break_i32: i32 = (old_break as u32 as i32);  // via u32 → i32 truncation (same as C)
     ```  
     But actually, **Rust’s `u32 as i32` is *defined* as wrapping modulo 2³² to signed**, per `std::mem::transmute` semantics (RFC 1623). In practice on 32/64-bit targets, it truncates to low 32 bits and reinterprets, matching C. ✅ Safe.  
     → **Assume target is little-endian, 2’s complement, and `as i32` is intended to match C behavior.**

4. **Ownership & side-effect rules**  
   - `delta`, `current`, `resize` are *consumed* (`FnOnce`).  
   - Each closure is called *at most once*, in strict order: `delta` → (if `Some`) `current` → (if `resize` call) `resize`.  
   - No storage, mutation, or aliasing of captured values outside the call chain.  
   - `resize` receives the *exact* delta value (no overflow check in Rust—handled by C in original).

5. **C behavior to preserve**  
   - `sys_sbrk(delta)` in C returns the *old* program break on success, `-1` on error.  
   - `delta` may be zero or negative (shrink or expand).  
   - Memory resize failure (e.g., due to OOM or limit) triggers return `-1` and leaves `brk` unchanged.  
   - On success, the new break is `old + delta`, but return value is `old`.  
   - No errno setting in Rust version (adapter responsibility may vary per environment).

6. **Edge cases to check (in Rust logic)**  
   - `delta()` returns `None` → early return `-1`.  
   - `resize` returns `false` → return `-1`.  
   - `current()` may return any `u32`, including `0`.  
   - Arithmetic `old_break + delta` is *not* performed in Rust—Rust only passes `delta` to `resize`.  
   - **No overflow check on `old_break + delta`** in Rust; C performs validation (per spec: “C checks arguments and resizes memory”).  
   - `resize` is called with the *original* `delta`, not `old_break + delta`. (Per prompt: “call resize once with the unchanged delta”.)

7. **Responsibility split**  
   - **Adapter function** (`sys_sbrk`):  
     - Enforces call order and guards.  
     - Converts closure results into control flow.  
     - Casts `old_break: u32` to `i32` preserving bit pattern.  
   - **Caller-provided closures**:  
     - `delta()`: Supplies delta (e.g., read syscall args or context).  
     - `current()`: Returns current `brk` value.  
     - `resize(delta)`: Performs actual memory resize and updates `brk` *if successful*; returns `true`/`false`.  
     - *All C validation (e.g., non-negative result, limits) is assumed handled by `resize` and `current` implementations.*

---

**Typed skeleton (to be filled in second pass)**  
```rust
pub fn sys_sbrk(
    delta: impl FnOnce() -> Option<i32>,
    current: impl FnOnce() -> u32,
    resize: impl FnOnce(i32) -> bool,
) -> i32 {
    // Step 1: Get delta
    let delta = match delta() {
        None => return -1,
        Some(d) => d,
    };

    // Step 2: Get old break
    let old_break = current();

    // Step 3: Attempt resize with original delta (not old_break + delta!)
    if !resize(delta) {
        return -1;
    }

    // Step 4: Return old break as i32, preserving 32-bit value
    old_break as i32
}
```
