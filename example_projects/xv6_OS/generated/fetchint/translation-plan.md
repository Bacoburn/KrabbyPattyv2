**Translation Brief: `fetchint` (xv6 x86 → Rust)**  
*Prepared for second-pass implementation.*

---

### 1. **Control-Flow Steps**
1. **Range validity check**:  
   - Verify that `address + 4 ≤ limit` **without wrapping** (i.e., no overflow in `address + 4`).  
   - If `limit < 4`, reject immediately.  
   - Reject if `address > limit - 4` *as computed in `u32`*, but avoid direct `limit - 4` if `limit < 4` (use saturating or overflow-aware arithmetic).  
   - *No* wrapping is allowed — if `address + 4` overflows `u32`, reject.

2. **Read & byte-order handling**:  
   - If accepted, read 4 bytes from `address` (in *little-endian*, matching x86).  
   - *Do not* perform any conversion—just raw load.

3. **Output behavior**:  
   - On acceptance: `bool = true`; *optional* side effect (e.g., write to output argument—see below).  
   - On rejection: `bool = false`; **no write** to output.

4. **Edge cases**:  
   - `limit == 0`, `limit == 1`, `limit == 2`, `limit == 3`: Always `false`.  
   - `address + 4` overflows `u32` (e.g., `0xFFFF_FFF0 + 4 == 0x1_0000_0004` → wraps): Reject.  
   - `address == limit`: Always `false` (needs 4 bytes, exclusive `limit` → `address + 4 ≤ limit` required).  
   - `address == limit - 4`: Accept *only if* `limit ≥ 4` and `limit - 4` computed *without underflow*.

---

### 2. **Rust Signature & Types**
```rust
pub fn fetchint(address: u32, limit: u32) -> bool {
    // Body to be implemented
}
```
- **Input types**: `address`, `limit` → `u32` (32-bit unsigned, matching x86 virtual addresses).  
- **Return type**: `bool` → `true` if fetch *succeeded* (range OK); `false` otherwise.  
- **No `unsafe` required** *in the signature*—but implementation will use `unsafe` internally for raw memory read (handled by kernel adapter, *not* this function).

---

### 3. **Bounds & Ownership Rules**
- **Address bounds**: `[address, address + 4)` must be a subset of `[0, limit)`.  
- **No wrapping**: Use checked arithmetic: `address.checked_add(4).is_none()` → reject.  
- **Pointer safety**: This function only *checks* range validity; it does *not* read memory.  
- **Memory access responsibility**:  
  - ✅ `fetchint`’s job: **Return `true` only if the 4-byte range is valid** (i.e., `address + 4 ≤ limit`, no overflow).  
  - ❌ Not its job: perform the actual load.  
- **Alias safety**: Input is `u32`—no aliasing issues.  

---

### 4. **C Behavior to Preserve**
- Function name: `fetchint`  
- C signature: `int fetchint(uint addr, uint limit, int *ip);`  
  - *Translation note*: The C version writes `*ip = *(int*)addr` on success and returns `1`.  
  - **In Rust**:  
    - Omit `*ip` (output argument) — instead, `fetchint` *only* checks validity and returns `bool`.  
    - The actual integer read is performed **by the caller** *after* `fetchint` returns `true`.  
- C contract:  
  - `return 1` iff `addr + 4 ≤ limit` (no overflow, 4-byte range fits), **and** all bytes are valid.  
  - `return 0` otherwise (invalid range, page fault prevented by `limit` check).  
- **No page-fault behavior assumed**: The `limit` parameter is a *software guard* (e.g., from `uvmlookup`), not hardware.

---

### 5. **Adapter Responsibilities (Kernel Layer)**
- ✅ Perform the actual `*ip = *(volatile int*)addr` (raw `u32` read) *only if* `fetchint(addr, limit)` returned `true`.  
- ✅ Handle unaligned reads (x86 allows unaligned `int` loads — fine).  
- ✅ Ensure `addr` is a *user-space* address (checked *before* calling `fetchint`).  

### 6. **Generated Function Responsibilities**
- ✅ Compute `address + 4` safely (checked add).  
- ✅ Compare with `limit` (non-overflowing, monotonic).  
- ✅ Reject if `limit < 4` (no room for 4-byte integer).  
- ✅ No side effects (pure range-check).

---

### 7. **Typed Skeleton (to be filled)**  
```rust
/// Returns true if a 4-byte little-endian integer can be safely read starting at `address`,
/// without exceeding `limit` (exclusive) and without address overflow.
pub fn fetchint(address: u32, limit: u32) -> bool {
    // 1. If limit < 4, no 4-byte range fits.
    // 2. Compute address + 4 with checked arithmetic; reject on overflow.
    // 3. Reject if address + 4 > limit (i.e., not ≤ limit).
    // 4. Otherwise, accept.
    // Implementation below to be completed.
    false
}
```

--- 

**Ready for second-pass**: Provide the concrete checked-arithmetic logic.  
All edge cases covered — no implicit assumptions.
