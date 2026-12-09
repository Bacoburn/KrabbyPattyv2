**Translation Brief: `setupkvm`**  
*For converting xv6’s `setupkvm()` C function to Rust.*

1. **C Function Contract (xv6 `kvm.c`)**  
   ```c
   int setupkvm(struct mappage *map, int mappings) {
       // Iterates i from 0 to mappings-1; returns 0 on first map failure, 1 otherwise.
       // Returns 1 (success) even if mappings == 0 (no calls to map).
       // On failure, caller (C side) must handle cleanup of allocated directory/mappings.
       for (int i = 0; i < mappings; i++) {
           if (!map[i].map()) return 0;   // map[i].map() returns int (1/0)
       }
       return 1;
   }
   ```
   *Note:* `struct mappage` is opaque to Rust; only the boolean return of its `map()` is needed.

2. **Rust Signature**  
   ```rust
   pub fn setupkvm(mappings: usize, mut map: impl FnMut(usize) -> bool) -> bool
   ```
   - `mappings: usize` (32-bit or 64-bit platform width; match C `int` → use `usize` for index range)
   - `map: impl FnMut(usize) -> bool` — closure invoked per index, returning `true` on success, `false` on failure.
   - Return: `bool` (`true` = success, `false` = early abort or zero mappings).

3. **Control-Flow Steps (Exactly)**  
   1. If `mappings == 0`, **return `true` immediately** (no calls to `map`).  
   2. For `i` in `0..mappings` (strictly increasing, zero-based):  
      - Call `map(i)`.  
      - If result is `false`, **return `false` immediately**.  
   3. If loop completes, return `true`.

4. **Integer & Bounds Rules**  
   - `mappings: usize` → Rust indices use `usize`.  
   - Bounds: `i ∈ [0, mappings-1]` (inclusive).  
   - *No overflow risk*: `mappings == usize::MAX` is valid but implausible; assume caller validates (xv6 uses `int`, but Rust uses `usize` for indexing).  
   - Strict monotonicity required: **must not skip or duplicate indices**.

5. **Ownership & Safety**  
   - Rust function owns *only* the closure and index; **does not own** any mapping descriptors or memory.  
   - C side retains ownership of:  
     - The `map` array (or object implementing `map[i].map()`),  
     - Page directory (e.g., `kpgdir`),  
     - Cleanup on failure (Rust returns `false` → C must free allocated resources).  
   - `map` closure is *trusted*; no safe assumptions about panics (xv6 has no unwind; treat as `!UnwindSafe`).  
     - *Implementation note*: If `map` panics, Rust behavior applies (stack unwind/abort). For strict xv6 parity, prefer `catch_unwind` if panics are possible — but xv6 C code assumes non-failing `map()`; assume closure is infallible.

6. **Edge Cases to Check**  
   - `mappings == 0`:  
     - ✅ Return `true` (no callbacks).  
   - `mappings == 1`:  
     - ✅ One call: `map(0)`.  
   - `mappings > 0` but `map(0) == false`:  
     - ✅ Return `false` after *one* call.  
   - `mappings` large:  
     - Ensure loop terminates (no overflow in `i < mappings` for `usize`).

7. **Responsibility Split**  
   | Action                      | Handled by Rust function | Handled by C adapter |
   |-----------------------------|--------------------------|----------------------|
   | Loop logic (indices, order) | ✅                       | —                    |
   | Return early on `false`     | ✅                       | —                    |
   | Cleanup on failure          | —                        | ✅ (e.g., `kvmfree`) |
   | Allocating/own mappings     | —                        | ✅ (`map` passed by C) |
   | Page directory management   | —                        | ✅ (`kpgdir`, etc.)  |

---

### Typed Skeleton (Body to be filled in second pass)

```rust
pub fn setupkvm(mappings: usize, mut map: impl FnMut(usize) -> bool) -> bool {
    // TODO: Handle zero mappings (early return)
    // TODO: Loop over indices 0..mappings, invoking `map(i)`, breaking on false
    // TODO: Return true only if all calls succeed
}
```
