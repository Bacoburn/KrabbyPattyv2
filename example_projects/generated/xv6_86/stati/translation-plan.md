**Translation Brief: `stati` (xv6-style inode stat handler)**  
*Target: Safe, explicit, bit-precise Rust translation of a kernel C function.*

---

### 1. **Control-Flow Steps**
1. **Input validation (not required here)** — C source assumes valid arguments; Rust may add debug asserts but must not affect production behavior.
2. **Cast `device`** (`u32` → `i32`) preserving all 32 bits, including sign interpretation via two’s complement (i.e., high bit = negative if set).  
   - *Key*: Do **not** clamp; reinterpret as signed 32-bit integer.
3. **Preserve remaining fields unchanged**: `inum: u32`, `kind: i16`, `links: i16`, `size: u32`.
4. **Return tuple** in exact positional order: `(device_i32, inum, kind, links, size)`.

> ✅ *No side effects, no allocation, no I/O.* Pure data recombination.

---

### 2. **Rust Signature & Constraints**
```rust
pub fn stati(
    device: u32,
    inum: u32,
    kind: i16,
    links: i16,
    size: u32,
) -> (i32, u32, i16, i16, u32)
```
- **Integer widths**: Exact as given: `u32`, `i16`, `i32`.
- **Bit preservation**:  
  - `device` bit pattern is *reinterpreted* as `i32` (e.g., `0xFFFFFFFF` → `-1i32`, `0x80000000` → `-2147483648i32`).  
  - All negative `i16` values (via two’s complement) must round-trip identically.
  - Zero (`0u32`/`0i16`) → `0i32`/`0i16`.
- **Ownership**: All inputs are `Copy`; no mutation or borrowing.

---

### 3. **C Behavior to Preserve**
- Function mirrors xv6’s `stati()` for populating a `stat` struct (e.g., `struct stat` fields: `dev`, `ino`, `type`, `nlink`, `size`).  
- C code reads an **inode lock** (handled externally) and *only updates* these 5 fields.  
- Rust translation is **pure** — the locking and memory writes are handled by the kernel adapter (see §5).

---

### 4. **Edge Cases to Check**
| Case                          | Expected Behavior (Rust)                     |
|-------------------------------|----------------------------------------------|
| `device = 0x8000_0000`        | Returns `-2147483648i32` (MSB set)           |
| `device = 0xFFFF_FFFF`        | Returns `-1i32`                              |
| `device = 0`                  | Returns `0i32`                               |
| `kind = -1i16`                | Returns `-1i16` (unchanged)                  |
| `links = 32768i16` (0x8000)   | Overflows `i16` → **UB in C**; Rust must preserve bit pattern (e.g., returns `32768i16`, which is `-32768i16` in signed interpretation). *C contracts assume valid link count < 32768.* |
| `size = 0`                    | Returns `0u32`                               |

> ⚠️ *Note:* Rust’s `i16::try_from()` is unnecessary — raw reinterpretation is safe and required.

---

### 5. **Responsibility Split**
| Component             | Responsibility                                |
|-----------------------|-----------------------------------------------|
| **Generated `stati`** | Pure function: cast `device` → `i32`, pass others. |
| **Kernel adapter**    | - Acquires inode lock <br> - Calls `stati()` <br> - Writes returned tuple into `stat` buffer (e.g., `(*stat).dev = device_i32`, etc.) |

---

### 6. **Typed Skeleton**
```rust
pub fn stati(
    device: u32,
    inum: u32,
    kind: i16,
    links: i16,
    size: u32,
) -> (i32, u32, i16, i16, u32) {
    // TODO: Implement cast and tuple assembly
    // Hint: Use `as i32` for `device`, and return tuple directly.
}
```
