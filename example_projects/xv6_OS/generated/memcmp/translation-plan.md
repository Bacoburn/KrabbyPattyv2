**Translation Brief: `memcmp` for xv6 x86 Kernel (C → Rust)**  
*Target: Safe Rust, minimal FFI, strict contract adherence.*

---

### 1. **C Behavior to Preserve**  
- Signature: `int memcmp(const void *s1, const void *s2, size_t n)`  
- Compares `n` bytes starting at `s1` and `s2`.  
- Reads bytes lexicographically from index `0` to `n-1`.  
- Stops early on first mismatch (byte values differ).  
- Returns `s1[i] - s2[i]` as *signed* `int`, where `i` is first mismatch index.  
  - **Important**: Subtraction is done on *unsigned* `u8` values, but result is cast to signed `int`.  
    Example: `0u8 - 255u8` → `-255i32` (not `1i32`, and not wrapping).  
- If all bytes equal (including `n=0`), returns `0`.  
- Reads **no bytes** if `n == 0`.  
- Does *not* treat `'\0'` as special — zero bytes are compared like any other.

---

### 2. **Rust Contract**  
```rust
pub fn memcmp(
    count: usize,
    mut read: impl FnMut(usize) -> (u8, u8),
) -> i32
```
- **`count`**: Number of byte pairs to consider.  
- **`read`**: Closure returning `(left_byte, right_byte)` for index `i`, for `0 ≤ i < count`.  
- **Order**: Must be called *in ascending order* from `i=0` upward, *at most once per index*.  
- **Early termination**: Call `read(i)` only up to the first `i` where bytes differ.  
- **Return semantics**:  
  - If all compared bytes equal → return `0`.  
  - Else → return `(left_byte as i32) - (right_byte as i32)`.  
  - **Never uses wrapping or saturating arithmetic** — pure signed integer subtraction.

---

### 3. **Integer Types & Bounds**  
| Symbol | Type      | Width | Notes |
|--------|-----------|-------|-------|
| `count` | `usize`  | platform | May be 0; never negative. |
| `left_byte`, `right_byte` | `u8` | 8 | Unsigned, 0–255. |
| Return value | `i32` | 32 | Signed, full range `[-255, 255]` possible. |

- **No overflow risk** in subtraction: `u8` max diff is `255 - 0 = 255`, `0 - 255 = -255` → both fit in `i32`.

---

### 4. **Ownership & Safety Rules**  
- **`read` closure is the only source of byte data** — no raw pointers or buffers.  
- `read` must be *safe to call up to `count` times* (no UB, no panics).  
- Implementation must **not** read beyond first mismatch or past `count-1`.  
- **No dynamic allocation**, no heap, no panics.  
- **No side effects** from `read` required (but allowed if desired; kernel will manage them).

---

### 5. **Edge Cases & Checks**  
| Case | Requirement |
|------|-------------|
| `count == 0` | Return `0` immediately; **must not call `read`**. |
| Mismatch at `i=0` | Return `left_byte as i32 - right_byte as i32`. |
| All bytes equal | Call `read` for all `i ∈ [0, count-1]`, then return `0`. |
| `count > 0`, mismatch at `i=count-1` | Stop after `read(count-1)`. |
| `count` very large | Stop at first mismatch — no performance requirement, but correctness only needs early exit. |
| `read(i)` returns same `(a, b)` twice | Implementation must *not* re-read — it may be called only once per index. |
| `read` panics or returns invalid data | Not the function's responsibility — caller must ensure `read` is well-behaved. |

---

### 6. **Responsibility Split**  
| Component | Responsibility |
|-----------|----------------|
| **`memcmp` function** | - Iterate `i` from `0` to `count-1` <br> - Call `read(i)` *only when needed* <br> - Subtract bytes as signed `i32` <br> - Return result or `0` |
| **Kernel adapter** (external to function) | - Provide `read` closure that safely reads from real memory (e.g., via page faults, VM, etc.) <br> - Ensure `read(i)` returns *valid* bytes for `i < count` <br> - Handle memory access errors (if any) at closure level |

---

### 7. **Typed Skeleton**  
```rust
pub fn memcmp(
    count: usize,
    mut read: impl FnMut(usize) -> (u8, u8),
) -> i32 {
    // TODO: Handle zero-count case first (short-circuit return 0)
    // TODO: Loop i in 0..count
    //   - call read(i)
    //   - compare bytes
    //   - on mismatch: return (left as i32) - (right as i32)
    // TODO: If loop completes without mismatch, return 0
}
```

> ✅ **Do not implement** — use this skeleton in the next request to fill the body.
