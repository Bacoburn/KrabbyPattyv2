**Translation Brief #1: `argptr` Control-Flow & Contract**

---

**1. Function Contract (C → Rust)**  
- **C signature (x86, xv6 `kernel/sysproc.c`):**  
  ```c
  int argptr(int addr, char *buf, int n, int max);  // *buf is output pointer; returns 0 on success, -1 on error
  ```  
  **Rust reinterpretation:**  
  ```rust
  pub fn argptr(address: i32, length: i32, limit: u32) -> bool
  ```  
  - `address`: bit-cast `i32` → treat as `u32` (no sign extension; preserve raw bit pattern).  
  - `length`: signed `i32`, must be **≥ 0**.  
  - `limit`: `u32`, defines exclusive upper bound (`[start, limit)`).  
  - **Return `true`** = valid range; `false` = invalid.  
  - **No pointer mutation** is done here — this is a *validation-only* helper. The adapter (e.g., kernel FFI) is responsible for mapping the address to a `&mut [u8]` *after* this passes.

---

**2. Control-Flow Steps (Ordered Validation)**  
1. **Convert `address` to `u32`**  
   - Use `address as u32`. Do *not* interpret as signed; preserve low 32 bits.  
   - *Rationale:* xv6 treats addresses as unsigned in `argaddr`/`argptr`, and `i32` argument may be negative due to caller conventions (e.g., `-1` for invalid), but the *bit pattern* is still used.  

2. **Check `length < 0`**  
   - Return `false` if `length < 0`.  
   - *Rationale:* Negative length is invalid per spec.  

3. **Check start ≥ limit**  
   - Compute `start: u32 = address as u32`.  
   - Return `false` if `start >= limit`.  
   - *Rationale:* Range start must lie strictly below the limit (per `limit` being exclusive).  

4. **Check range length overflow (wrap-safe)**  
   - Compute `end_exclusive = start.checked_add(length as u32)`.  
   - Return `false` if `checked_add` returns `None` (i.e., overflow) **or** `end_exclusive > limit`.  
   - *Rationale:*  
     - A wrap would imply `end < start`, which violates monotonicity.  
     - `end_exclusive` may equal `limit` (range is `[start, limit]`), so `end_exclusive <= limit` is required.  

5. **Zero-length edge case**  
   - A zero `length` is valid *iff* `start < limit`.  
   - Steps 3 and 4 already cover this: if `length == 0`, `end_exclusive == start`, and `start < limit` → valid.  

6. **All checks passed → return `true`.**

---

**3. Integer Types & Bounds**  
| Param     | Rust type | C origin       | Width | Signedness | Special handling          |
|-----------|-----------|----------------|-------|------------|---------------------------|
| `address` | `i32`     | `int addr`     | 32-bit| signed     | Cast to `u32` (bitwise)   |
| `length`  | `i32`     | `int n`        | 32-bit| signed     | Reject `< 0`; cast to `u32` |
| `limit`   | `u32`     | `int max`      | 32-bit| unsigned   | Exclusive upper bound     |

- All arithmetic uses `u32` after casting.  
- Use `checked_add` to avoid silent wrap.

---

**4. Ownership & Safety**  
- **Pure function**: no mutation, no panics, no I/O.  
- **No unsafe needed** if all operations are safe (they are).  
- **No aliasing**: returns only a boolean; does *not* interact with memory.  
- **Adapter responsibility**: After `argptr(...)` returns `true`, the kernel adapter must:  
  - Verify `address` is user-accessible (e.g., via `uaccess` checks).  
  - Map `address..(address + length as u32)` to a `&mut [u8]`.  
  - Ensure the mapped memory doesn’t overlap kernel space.  
- This function is *only* for numeric range validation.

---

**5. Edge Cases to Validate**  
| Case                              | Expected | Reason                                                  |
|-----------------------------------|----------|---------------------------------------------------------|
| `length = -1`                     | `false`  | Negative length                                         |
| `address = 0xFFFFFFFF_i32`        | `false`  | Start = 0xFFFF_FFFF ≥ limit (for any finite limit)     |
| `address = 0xFFFF_FFE_i32`, `limit = 0x10000`, `length = 3` | `false` | `start = 0xFFFE`, `end = 0x10001 > limit` (wrap) |
| `address = 0xFFFF_FFF_i32`, `limit = 0x10000`, `length = 1` | `false` | `start = 0xFFFF`, `end = 0x10000` → `end == limit` is **valid** → `true` |
| `address = 0`, `limit = 100`, `length = 0` | `true` | Zero range below limit                                |
| `address = 99`, `limit = 100`, `length = 1` | `true` | End = 100 = limit → valid                            |
| `address = 100`, `limit = 100`, `length = 0` | `false` | Start ≥ limit                                        |

---

**6. Typed Skeleton (Rust)**  
```rust
pub fn argptr(address: i32, length: i32, limit: u32) -> bool {
    // Step 1: Convert address to u32 (bit pattern only)
    let start: u32 = address as u32;

    // Step 2: Reject negative length
    if length < 0 {
        return false;
    }

    // Step 3: Reject start >= limit
    if start >= limit {
        return false;
    }

    // Step 4: Check end_exclusive = start + length does not overflow or exceed limit
    let length_u32: u32 = length as u32;
    match start.checked_add(length_u32) {
        Some(end) if end > limit => false,
        None => false, // overflow
        Some(_) => true,
    }
}
```

> **Note**: Step 3’s check `start >= limit` also covers `length = 0` cases where `start == limit`.  
> The `match` pattern covers all overflow/limit-exceed cases.  

Proceed to second request for implementation and testing.
