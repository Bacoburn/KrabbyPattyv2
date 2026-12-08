**Translation Brief #1: `growproc` (C → Rust)**  
*For a small C-to-Rust translation of the xv6 x86 kernel*

---

### 1. **Function Contract (Reference C Behavior)**  
From `kalloc.c` (xv6):
```c
// Grow process memory by `delta` bytes. Return new end address on success,
// or -1 on failure (not implemented in minimal xv6; always succeeds).
// *Always succeeds in basic xv6; we preserve wrapping semantics.*
uint
growproc(uint len, int delta)
{
  len += delta;
  if (len < 0)  // BUG?—C unsigned comparison; actually `len` is uint, so `len < 0` is *always false*
    len = 0;
  return len;
}
```
> **Note**: In xv6 (C), `uint` is `unsigned int`, and `len += delta` *wraps* on underflow/overflow (UB in C, but defined in practice on x86). The `if (len < 0)` check is **never true** (unsigned < 0 is always false). So the effective behavior is:  
> **`len = (uint)( (int)len + delta )`**, with *wrapping on overflow/underflow* per two’s complement.

However, the user’s specification *explicitly overrides* xv6’s actual code:  
- We **must return** `(direction, target)`  
- `direction = sgn(delta)` (1, -1, or 0)  
- `target = current.wrapping_add(delta as u32)`  
- No failure case (`-1` return is *not* used); return is always valid.

---

### 2. **Rust Signature & Types**  
- **Function**:  
  ```rust
  pub fn growproc(current: u32, delta: i32) -> (i32, u32)
  ```  
- **Types**:  
  - `current`: `u32` (process brk/end address, unsigned 32-bit)  
  - `delta`: `i32` (signed 32-bit byte change)  
  - `direction`: `i32` ∈ {−1, 0, 1}  
  - `target`: `u32` = `current.wrapping_add(delta as u32)`  

---

### 3. **Control-Flow Steps**  
1. **Compute `direction`**:  
   ```rust
   let direction = if delta > 0 { 1 } else if delta < 0 { -1 } else { 0 };
   ```  
2. **Compute `target`**:  
   ```rust
   let target = current.wrapping_add(delta as u32);
   ```  
3. **Return tuple**: `(direction, target)`  

> ✅ No panics, no error handling, no bounds checks beyond *wrapping*.

---

### 4. **Edge Cases (Explicitly Required)**  
| Input (`current`, `delta`) | Expected `(direction, target)` | Rationale |
|---------------------------|-------------------------------|----------|
| `(4096, -1)`              | `(-1, 4095)`                  | `4096 - 1 = 4095`, sign = −1 |
| `(0, -1)`                 | `(-1, 0xFFFF_FFFF)`           | Underflow wraps: `0 + 0xFFFF_FFFF = 0xFFFF_FFFF` |
| `(4096, 0)`               | `(0, 4096)`                   | Zero delta → direction 0, target unchanged |
| `(0xFFFFFFFF, 1)`         | `(1, 0)`                      | Overflow wraps: `0xFFFFFFFF + 1 = 0x1_0000_0000 → 0` |
| `(1, -2)`                 | `(-1, 0xFFFF_FFFD)`           | `1 - 2 = -1 → wraps to 0xFFFF_FFFF - 1 = 0xFFFF_FFFD` |

---

### 5. **Ownership & Safety Rules**  
- `current` and `delta` are **owned, immutable inputs** (no mutation).  
- No heap/stack borrowing or `unsafe` needed.  
- `delta as u32` uses *bit-wise cast* (same as C `(uint)delta`), *not* `TryFrom`.  
- Wrapping arithmetic is *always* via `wrapping_add`, never checked.  

---

### 6. **Responsibility Boundaries**  
| Part | Handled by Generated Function? | Notes |
|------|-------------------------------|-------|
| Sign extraction (`direction`) | ✅ Yes | Based *only* on `delta` sign |
| Wrapping addition (`target`) | ✅ Yes | Via `u32::wrapping_add` |
| Validation (e.g., `delta < 0` check) | ✅ Yes | For direction only; no size checks |
| Integration with page tables/memory | ❌ No | Left to *kernel adapter* (outside this function) |
| Failure reporting (e.g., OOM) | ❌ No | Per spec, `growproc` is infallible |

---

### 7. **Typed Skeleton (Rust)**  
```rust
pub fn growproc(current: u32, delta: i32) -> (i32, u32) {
    // TODO: compute direction
    // TODO: compute target
    // TODO: return (direction, target)
}
```

➡️ *Ready for second-pass implementation.*
