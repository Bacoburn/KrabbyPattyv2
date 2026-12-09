**Translation Brief #1: `piperead` Control-Flow and Specification**

1. **Function Signature & ABI Contract**
   - **Rust signature**:  
     `pub fn piperead(nread: u32, nwrite: u32, write_open: bool, requested: i32) -> Option<u32>`
   - **Integer widths & types**:
     - `nread`, `nwrite`, `requested as u32` (after clamping) are unsigned 32-bit.
     - `requested` is signed 32-bit (C `int`), so may be negative.
   - **Ownership/aliasing**: Pure function—no side effects; takes *values*, not references. Does *not* handle locking, sleeping, or copying—these are handled by the *kernel adapter* calling this function.

2. **C Behavior to Preserve (xv6-style semantics)**  
   - A pipe is represented logically by `(nread, nwrite, write_open)`.  
   - When `nread == nwrite` and `write_open`, the pipe is *blocked* (no data, writes still possible), so the caller must *sleep and retry*—this function *does not sleep*, but indicates *blocking* by returning `None`.  
   - Otherwise:
     - If `write_open` is false and `nread == nwrite`, pipe is *closed and empty* → return `Some(0)`.  
     - Otherwise, compute how many bytes can be read: `max(0, nwrite - nread)` (use `wrapping_sub` to avoid overflow, per xv6’s `int` arithmetic), but cap at `requested`.  
       - Clamp `requested` to non-negative *before* casting: `max(0, requested)` as `u32`.  
       - Then take `min(clamped_requested, nwrite.wrapping_sub(nread))`.  
   - *Note*: xv6 uses `int` arithmetic, so `nwrite - nread` may wrap if `nwrite < nread`. We preserve that with `wrapping_sub`.

3. **Edge Cases & Validation**
   - ✅ `nread == nwrite && write_open == true` → `None`
   - ✅ `nread == nwrite && write_open == false` → `Some(0)`
   - ✅ `nwrite < nread` (corrupt state?): `wrapping_sub` yields low value (e.g., `0u32.wrapping_sub(1u32) == 0xFFFF_FFFF`), but *vulnerability or corruption*? In practice, xv6 enforces `nwrite >= nread`, but we preserve the C semantics. The caller should prevent this; we do *not* `panic!`.
   - ✅ `requested < 0`: clamp to `0` before comparison → `Some(0)` if `nread == nwrite && !write_open`, else `Some(min(0, ...)) = Some(0)`.
   - ✅ `requested == 0`: always returns `Some(0)`, *except* when `nread == nwrite && write_open`, where it returns `None` (per spec).

4. **Kernel Adapter Responsibilities (NOT in this function)**
   - Holds/maintains the pipe lock during calls.
   - Repeatedly calls `piperead()` in a loop:
     - If `piperead()` returns `None`: sleeps (e.g., via `sleep()`) and retries.
     - If `Some(n)` returned: proceeds to copy `n` bytes (bounded by `n`) from the pipe buffer, update `nread`, and release the lock.

5. **Generated Function Responsibilities**
   - *Only* compute and return `Option<u32>` based on the inputs.
   - Must *not*:
     - Access global state (e.g., pipe struct fields).
     - Allocate, sleep, or mutate.
     - Assume invariants (e.g., `nread <= nwrite`). Use safe arithmetic with `wrapping_sub`.

---

**Typed Skeleton (Second Pass Will Fill Body)**

```rust
pub fn piperead(
    nread: u32,
    nwrite: u32,
    write_open: bool,
    requested: i32,
) -> Option<u32> {
    // Step 1: Check blocking condition
    // Step 2: If not blocked, compute clamped requested and available
    // Step 3: Return appropriate Some or None per spec
    // DO NOT: panic, allocate, mutate, or sleep
}
```
