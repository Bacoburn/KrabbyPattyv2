Here is a **numbered translation brief** for converting the xv6 `balloc` function from C to Rust, following your specification. This brief is designed to be consumed by a second-pass implementation.

---

### **Translation Brief for `balloc` (xv6 x86 → Rust)**

#### **0. Overall contract & responsibilities**
- **Adapter responsibility**:  
  - Provides `total`, `bits_per_page`, and a `try_page` closure that mimics the `bread`/`brelse`/`log_write`/`bzero` sequence:  
    - `try_page(base, valid)` returns an opaque token `T` (e.g., a buffer-like handle) if the page is allocatable, else `None`.  
    - On success, the adapter **must**:  
      (a) Mark the found bit (e.g., via the `T` handle),  
      (b) Log the write (e.g., via `log_write` hook),  
      (c) Release the buffer (e.g., via `brelse` hook),  
      (d) Zero the allocated block (e.g., via `bzero` hook),  
      (e) Return the block index (`base + found_bit`) as part of `T`, or transform it into a suitable return value.  
  - **On exhaustion**: Map to the Rust equivalent of `panic!("balloc: out of blocks")`.  
- **Generated function responsibility**:  
  - Pure control-flow logic: *scan bitmap in chunks* and delegate to `try_page`.  
  - **Must not** perform allocation, logging, or zeroing — those are adapter responsibilities.  
  - Must **not** mutate shared state (only `try_page` may, via interior mutability or借用 patterns).

---

#### **1. `balloc` (public entry point)**  
**Signature**:  
```rust
pub fn balloc<T>(
    total: u32,
    bits_per_page: u32,
    try_page: impl FnMut(u32, u32) -> Option<T>,
) -> Option<T>
```

**Behavior & Flow**:  
1. If `total == 0`, return `None` immediately.  
2. Initialize `base = 0`.  
3. Loop while `base < total`:  
   - Compute `valid = min(bits_per_page, total - base)`  
   - Call `try_page(base, valid)`  
   - If `Some(t)` is returned:  
     - **Adapter responsibility**:  
       - Mark bit (e.g., via `t.mark_used()` or similar),  
       - Call `log_write`, `brelse`, `bzero` (on the block corresponding to `base + found_bit`).  
       - Return `Some(t)` — where `t` contains or yields the allocated block index.  
   - If `None`:  
     - Increment `base += valid`, continue.  
4. If loop exhausts without success → adapter must panic (see below).  

**Edge cases**:  
- `bits_per_page > 0` is guaranteed (per spec).  
- `base + valid` never overflows `total` (since `valid ≤ total - base`).  
- `base` never exceeds `total - 1` (loop condition `base < total`).

---

#### **2. `balloc_find` (helper for scanning a bitmap page)**  
**Signature**:  
```rust
pub fn balloc_find(bitmap: &[u8], valid_bits: u32) -> Option<u32>
```

**Behavior & Flow**:  
1. If `valid_bits == 0`, return `None`.  
2. Check: `valid_bits > 8 * bitmap.len()` → return `None`.  
3. For `i` in `0..valid_bits`:  
   - Byte index = `i / 8`  
   - Bit offset in byte = `i % 8`  
   - Bit mask = `1 << bit_offset`  
   - If `(bitmap[byte] & mask) == 0` → return `Some(i)`.  
4. If no clear bit found → `None`.  

**Notes**:  
- Low bit first in byte (LSB = bit 0) → consistent with xv6: `m = 1 << (bi % 8)`.  
- Bits beyond `valid_bits-1` are ignored (padding).  
- `i` fits in `u32` (since `valid_bits ≤ 8 * max_slice_len`, and `usize` is ≥ `u32` on x86).

---

#### **3. Typed skeleton for `balloc` (body to be filled in second pass)**  
```rust
pub fn balloc<T>(
    total: u32,
    bits_per_page: u32,
    mut try_page: impl FnMut(u32, u32) -> Option<T>,
) -> Option<T> {
    // Edge case: total == 0
    if total == 0 {
        return None;
    }

    let mut base: u32 = 0;

    while base < total {
        // Compute valid bits for this page
        let remaining = total.saturating_sub(base);
        let valid = if bits_per_page <= remaining {
            bits_per_page
        } else {
            remaining
        };

        match try_page(base, valid) {
            Some(token) => {
                // Adapter will handle: mark bit, log_write, brelse, bzero, return token with index
                // Return immediately on first success.
                return Some(token);
            }
            None => {
                // Advance base by the number of bits just scanned
                base += valid;
            }
        }
    }

    // Exhausted: adapter must panic here (not in balloc itself).
    // So this point should never be reached.
    // (Or: panic!("balloc: out of blocks"); if adapter forgets to handle.)
    panic!("balloc: out of blocks");
}
```

> ✅ *This skeleton preserves xv6 semantics and contract: monotonic scan, early return, no side effects in `balloc` itself.*

---

#### **4. Adapter design constraints**  
- `try_page` closure must be **re-entrant safe** and may hold mutable state (e.g., current bitmap page, lock).  
- On success:  
  - Adapter **must not** call `try_page` again for the same block.  
  - Adapter **must** zero the block *after* marking the bit ( xv6 order: `log_write` → `brelse` → `bzero`).  
- If `try_page` returns `None`, the adapter must *release the buffer* (e.g., `brelse`) before returning `None`.  

**Panic mapping**:  
- xv6’s `panic("balloc: out of blocks")` → Rust `panic!("balloc: out of blocks")`.  
- May be triggered by the adapter when all pages return `None` *and* `balloc` exhausts the search loop.  

---

Let me know when you're ready for the second pass (implementation of the body and adapter).
