**Translation Brief: `memmove` (xv6-style, C → Rust)**  
*Target: x86 kernel context, physical/virtual addresses as `usize`, no heap/allocator used.*

---

1. **Control-flow steps**  
   1. If `count == 0`, return `false`.  
   2. If `destination == source`, return `false`.  
   3. If `destination < source`:  
      - Copy `count` bytes forward from `source` to `destination`.  
      - Return `false` (forward copy, no backward copy needed).  
   4. If `destination > source`:  
      - Compute `distance = destination - source`.  
      - If `distance < count`, return `true` (backward copy required).  
      - Else (`distance >= count`), copy `count` bytes backward (from high to low) and return `false`.  
   *(Note: C `memmove` returns `dst`; here we only report *if* a backward copy is necessary.)*

2. **Rust signature & integer specs**  
   - `pub fn memmove(destination: usize, source: usize, count: usize) -> bool`  
   - All integers are `usize` (32-bit on x86-32, 64-bit on x86-64), no overflow:  
     - `destination - source` is always non-negative (since `destination > source` in this branch).  
     - No `checked_sub` needed—branch ordering guarantees `destination >= source` before subtraction.

3. **Bounds & ownership rules**  
   - **No memory safety checks**: caller guarantees `source..source+count` and `destination..destination+count` are valid, non-aliasing (or aliased in safe way), and mapped.  
   - Rust function performs raw pointer dereferences — must use `core::ptr::copy` / `copy_nonoverlapping`.  
   - No `unsafe` inside this function signature visible to callers; the *implementation* will be `unsafe`, but the *signature is safe*.  
   - The function does **not** allocate, mutate globals, or depend on OS state.

4. **C behavior to preserve**  
   - C `memmove` returns the original `destination` pointer.  
   - Here, we do **not** return the pointer — only a `bool` indicating whether a *backward copy* is required.  
   - Thus: `true` ↔ overlapping regions with `dest > src` and `dest - src < count` (i.e., backward copy necessary).  
   - `false` otherwise (non-overlapping or safe forward copy, or zero length, or identical addresses).  
   - This matches xv6’s `memmove` semantics *for the purpose of detecting backward copy*, but note: xv6’s real `memmove` *does* the copy inline. This is a *predicate version* for adapter use.

5. **Edge cases to check**  
   - `count == 0`: return `false`.  
   - `destination == source`: return `false`.  
   - `destination > source` but `destination - source == count`: return `false` (adjacent, no overlap, forward copy suffices).  
   - `destination > source` and `destination - source < count`: return `true`.  
   - `destination < source`: return `false`.  
   - **No wraparound risk**: addresses are valid `usize`, subtraction is safe due to branch ordering.

6. **Responsibility split**  
   - **Generated function (`memmove`)**:  
     - Compute order, distance, and return `true`/`false`.  
     - Must *not* perform the copy (per requirement).  
   - **Kernel adapter (caller)**:  
     - When `true`: performs a *backward* copy using `ptr::copy_nonoverlapping` from `source+count-1` downwards.  
     - When `false`: performs a *forward* copy using `ptr::copy_nonoverlapping` from `source` upwards.  
     - Validates address ranges (e.g., no overlap with kernel protected memory) *before* calling this predicate.

---

**Typed Skeleton (to be fleshed in second pass)**  
```rust
use core::ptr;

/// Returns `true` iff a *backward* copy is required to avoid corruption.
/// This occurs when `dest > src` and `dest - src < count`.
/// Does *not* perform the copy.
pub fn memmove(destination: usize, source: usize, count: usize) -> bool {
    if count == 0 {
        return false;
    }
    if destination == source {
        return false;
    }

    if destination < source {
        // Forward copy is safe
        return false;
    }

    // destination > source
    let distance = destination - source;
    if distance < count {
        // Overlap: backward copy required
        true
    } else {
        // No overlap or non-overlapping with safe forward copy
        false
    }
}
```

*Note: Implementation is `unsafe` in body (no raw ptr use yet), but safe signature per Rust ABI. The actual copy is delegated to the caller.*
