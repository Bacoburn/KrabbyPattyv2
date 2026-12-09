**Translation Brief #1: `loaduvm`**

**1. Purpose & Scope**  
Translate the C kernel function `loaduvm` into a pure Rust function with strict behavioral equivalence. The function validates page alignment and decomposes a byte count into aligned and remainder portions—*without* interacting with memory, I/O, or C code. The Rust version is a *pure functional guard* preceding actual page I/O (handled elsewhere in C or later Rust phases).

**2. Input & Output Contract**  
- **Input**:  
  - `address: u32` — physical or virtual address (must be 4 KiB-aligned for success)  
  - `size: u32` — byte count to load (0 ≤ size ≤ 0xFFFF_FFFF)  
- **Output**:  
  - `Option<(u32, u32)>` — `None` on misalignment; `Some((aligned_size, remainder))` on success  
    - `aligned_size`: largest multiple of 4096 (0x1000) ≤ `size`  
    - `remainder`: `size - aligned_size`, i.e., `size & 0xFFF`  
  - Both tuple components are `u32`, zero-based, and sum to `size` *only when no overflow occurs* (but Rust arithmetic is modulo, matching C `u32` behavior).

**3. Alignment Check Rule**  
- **MUST reject** if `address & 0xFFF != 0` — **even when `size == 0`**.  
- Alignment is *independent* of `size`; alignment failure is unconditional.

**4. Split Logic**  
- When aligned:  
  - `aligned_size = size & !0xFFF_u32`  
  - `remainder = size & 0xFFF_u32`  
- Use bitwise masking only — *no arithmetic*, *no rounding up*, *no address arithmetic*.  
- Both masks are compile-time constants: `!0xFFF_u32 == 0xFFFF_F000`, `0xFFF == 0x0000_0FFF`.

**5. Edge Cases & Guarantees**  
| Case                          | Expected Output          | Rationale |
|-------------------------------|--------------------------|-----------|
| `address & 0xFFF != 0`        | `None` (any `size`)      | Misalignment fail |
| `address & 0xFFF == 0`, `size == 0` | `Some((0, 0))`         | 0 is aligned; 0 = 0×4096 + 0 |
| `size == 0x1000` (4096)       | `Some((4096, 0))`        | Perfect page |
| `size == 0x1001` (4097)       | `Some((4096, 1))`        | 1-byte remainder |
| `size == 0xFFFF_FFFF`         | `Some((0xFFFF_F000, 0xFFF))` | Max u32 splits into full pages + max remainder |

**6. Rust Implementation Rules**  
- **Signature**: `pub fn loaduvm(address: u32, size: u32) -> Option<(u32, u32)>`  
- **No imports**, **no extern**, **no pointers**, **no unsafe blocks**, **no calls**.  
- Use only core ops: `&`, `!`, bitwise constants, conditional branching.  
- `!0xFFF_u32` must be computed at compile time (no runtime `!`).  
- No panics; `None` is the only failure path.

**7. Ownership/Borrowing**  
- All values are `Copy`; no ownership transfer. Return by value.

**8. Responsibilities Split**  
- **Rust function** *only*:  
  - Validates alignment (`address & 0xFFF == 0`).  
  - Computes `(size & !0xFFF, size & 0xFFF)`.  
  - Returns `Option` accordingly.  
- **C kernel** *handles*:  
  - Actual page reads, memory mapping, permissions, error codes beyond alignment.  
  *(This function is purely a precondition checker.)*

---

**Skeleton (for second request)**  
```rust
pub fn loaduvm(address: u32, size: u32) -> Option<(u32, u32)> {
    // TODO: Check alignment and return None if misaligned
    // TODO: Compute aligned_size and remainder via masks
    // TODO: Return Some((aligned_size, remainder))
}
```
