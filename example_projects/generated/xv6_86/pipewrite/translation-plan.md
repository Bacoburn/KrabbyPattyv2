**Translation Brief #1: `pipewrite` — Control-Flow & Contract Specification**

1. **Function Signature (Rust)**  
   `pub fn pipewrite(nread: u32, nwrite: u32, remaining: u32, capacity: u32) -> u32`

2. **C Behavior to Preserve (from original xv6 `pipewrite`)**  
   - Computes how many bytes *can* be written now:  
     `available = capacity - (nwrite - nread)` (clamped to `[0, capacity]`)  
   - Returns `min(remaining, available)`, but never exceeds what fits in the pipe.  
   - Returns `0` if the pipe is full (`available == 0`) **or** if `remaining == 0`.  
   - The C caller holds a lock, may block on full pipe (sleep + retry), and handles actual byte copying.

3. **Key Control-Flow Steps (Rust Implementation Plan)**  
   1. Compute `occupancy = nwrite.wrapping_sub(nread)`.  
      - *Rationale*: Wrapping subtract avoids panic on overflow; `nwrite < nread` wraps (valid in circular buffer).  
   2. Clamp `occupancy` to `capacity` (i.e., `occupancy = min(occupancy, capacity)`).  
      - *Rationale*: Pipe state may be inconsistent (e.g., due to overflow); safety against invalid `nwrite - nread > capacity`.  
   3. Compute `available = capacity.saturating_sub(occupancy)`.  
      - *Rationale*: `saturating_sub` ensures non-negative result; `available ∈ [0, capacity]`.  
   4. If `remaining == 0` **or** `available == 0`, return `0`.  
   5. Otherwise, return `min(remaining, available)`, i.e. `remaining.min(available)`.

4. **Bounds, Widths, & Ownership Rules**  
   - All inputs and output are `u32` (32-bit unsigned, matching xv6’s `int` on 32-bit x86; `int` used as `uint` in xv6).  
   - No heap allocation or references; pure arithmetic → `no_std`-friendly.  
   - `None` of the inputs are mutated (all `Copy`).  
   - Ownership: function takes *values*, returns *value*; no borrow or side effects.

5. **Edge Cases to Check (in tests / validation)**  
   - `nwrite == nread` → `occupancy = 0`, `available = capacity`  
   - `nwrite = nread + capacity` → `occupancy = capacity`, `available = 0`  
   - `nwrite < nread` (wrapped) → `occupancy = nwrite + 2^32 - nread`, but must be ≤ `capacity`; clamp ensures safety  
   - `remaining = 0` → always return `0`  
   - `remaining > available` → return `available`  
   - `capacity = 0` → `available = 0`, return `0`  
   - Large `nwrite - nread` (e.g. `nwrite = 0`, `nread = 1`, `capacity = 10`) → occupancy wraps → clamp to `capacity`.

6. **Responsibilities Split**  
   - ✅ **Generated function (`pipewrite`)**  
     - Pure arithmetic logic (steps above).  
     - Validate inputs against the contract (no `NaN`, no `usize` assumptions).  
     - Return the count of *currently writable* bytes.  
   - ❌ **Kernel adapter (outside this function)**  
     - Acquiring/releasing locks (C caller owns lock).  
     - Sleeping/waking on full/empty pipe.  
     - Copying data into/out of pipe buffer.  
     - Handling partial writes (this function only returns *available space*; caller decides how much to copy).

---

**Typed Skeleton (to be filled in second pass)**

```rust
pub fn pipewrite(nread: u32, nwrite: u32, remaining: u32, capacity: u32) -> u32 {
    // 1. Compute occupancy (circular buffer: nwrite - nread mod 2^32)
    let occupancy = nwrite.wrapping_sub(nread);

    // 2. Clamp occupancy to capacity
    let occupancy = occupancy.min(capacity);

    // 3. Compute available space
    let available = capacity.saturating_sub(occupancy);

    // 4. Handle zero cases
    if remaining == 0 || available == 0 {
        return 0;
    }

    // 5. Return the minimum of remaining and available
    remaining.min(available)
}
```
