**Translation Brief #1: `idestart` (x86 IDE Controller Task-File Builder)**  
*Purpose: Convert C-style IDE task-file preparation logic into a safe, bounded Rust function.*

---

### 1. **Reference C Contract & Behavior**
- **Function signature (C):**  
  `uint8_t* idestart(uint32_t block, uint32_t blocks, uint32_t sectors, uint32_t device, bool dirty);`  
  Returns pointer to 6 `uint8_t` values (task-file bytes), or `NULL` on error.
- **Error conditions (checked *in order*):**
  1. If `block >= blocks` → return `NULL` (treated as `Err(1)`).
  2. If `sectors > 7` → return `NULL` (treated as `Err(2)`).
- **Normal path:**
  - Compute `first_sector = block.wrapping_mul(sectors)`.
  - Compute 6 task-file bytes in *exact order*:
    1. `sectors` (cast to `u8`)
    2. `first_sector & 0xFF`
    3. `(first_sector >> 8) & 0xFF`
    4. `(first_sector >> 16) & 0xFF`
    5. `0xE0 | ((device & 1) << 4) | ((first_sector >> 24) & 0x0F)`
    6. Command byte:  
       - `0x20` if `sectors == 1 && !dirty` (read),  
       - `0x30` if `sectors == 1 && dirty` (write),  
       - `0xC4` if `sectors != 1 && !dirty` (read multiple),  
       - `0xC5` if `sectors != 1 && dirty` (write multiple).

- **Assumptions:**
  - `device` is 0 or 1 (master/slave), masked with `& 1`.
  - `sectors` is in range `1..=7` on success (per error check).
  - Buffer management, waiting, register writes, and data transfer are handled *outside* (by kernel adapter).
  - `dirty` is boolean (`bool` → `bool`).

---

### 2. **Rust Translation Rules**
| Aspect | Rule |
|-------|------|
| **Return type** | `Result<[u8; 6], i32>` (exact 6-byte array) |
| **Error codes** | `Err(1)` if `block >= blocks`; `Err(2)` if `sectors > 7` |
| **Integer widths** | All inputs `u32`; internal arithmetic `u32`; output `u8` (safe truncation via `as u8` or bitwise ops) |
| **Wrapping behavior** | `block.wrapping_mul(sectors)` (preserves C’s `unsigned int` overflow semantics) |
| **Ownership** | `Result<[u8; 6], i32>` owns the data; no heap allocation. |
| **Bounds** | `sectors ∈ [1,7]` on success path. |
| **Safety** | No `unsafe` inside function body (only for raw register I/O *outside*). |

---

### 3. **Control-Flow Steps (in order)**

1. **Error check #1**:  
   `if block >= blocks { return Err(1); }`

2. **Error check #2**:  
   `if sectors > 7 { return Err(2); }`

3. **Compute first sector**:  
   `let first_sector = block.wrapping_mul(sectors as u32);`  
   *(Note: `sectors as u32` redundant, but clarifies intent.)*

4. **Prepare task-file bytes** (order matters):
   - `b0 = sectors as u8`
   - `b1 = (first_sector & 0xFF) as u8`
   - `b2 = ((first_sector >> 8) & 0xFF) as u8`
   - `b3 = ((first_sector >> 16) & 0xFF) as u8`
   - `b4 = 0xE0 | (((device & 1) << 4) | ((first_sector >> 24) & 0x0F)) as u8`
   - `b5 = command_byte(...)`

5. **Command byte logic**:
   - `if sectors == 1` → `if dirty { 0x30 } else { 0x20 }`
   - `else` → `if dirty { 0xC5 } else { 0xC4 }`

6. **Return** `Ok([b0, b1, b2, b3, b4, b5])`.

---

### 4. **Boundary & Edge Cases**
| Case | Expected behavior |
|------|-------------------|
| `block == blocks` | `Err(1)` (per `>=`) |
| `sectors == 0` | `Err(2)` (since `0 > 7` is false, but `sectors == 0` is invalid; **check**: contract says `sectors > 7` → Err(2); but in practice `sectors >= 1`. **Clarify**: if `sectors == 0`, should it error? C likely assumes `sectors >= 1`; per spec, only `>7` is checked. So `sectors=0` passes checks → `first_sector=0`, `command=0x20/0x30`. But `sectors=0` is nonsensical — verify if C code relaxes. *Stick to spec: only Err(2) if `sectors > 7`.*** |
| `device == 2` | `device & 1` → `0`, so safe. |
| `first_sector >= 2^28` | `b4` masks lower 4 bits of high byte; truncation is fine (per IDE spec: LBA28 uses bits 24–27 in `b4`). |
| `sectors == 7`, `block == 0x1FFFFFFF` (max safe mul) | `wrapping_mul` handles overflow; result is mod 2³². |

> ✅ **Per spec**: Only two explicit error checks. Do *not* add implicit checks (e.g., `sectors == 0`) unless specified.

---

### 5. **Responsibility Boundaries**
| Function (`idestart`) | Kernel Adapter (caller) |
|------------------------|--------------------------|
| - Input validation & error codes<br>- Task-file byte generation (6 bytes)<br>- Command byte selection (read/write, 1 vs >1 sector) | - Check device readiness (e.g., poll BSY/DRQ)<br>- Write task-file bytes to IDE registers<br>- Transfer data (DMA/pio) for writes<br>- Handle interrupt ack & completion |

---

### 6. **Typed Skeleton (Rust)**

```rust
pub fn idestart(
    block: u32,
    blocks: u32,
    sectors: u32,
    device: u32,
    dirty: bool,
) -> Result<[u8; 6], i32> {
    // 1. Error checks
    if block >= blocks {
        return Err(1);
    }
    if sectors > 7 {
        return Err(2);
    }

    // 2. Compute first sector
    let first_sector = block.wrapping_mul(sectors);

    // 3. Prepare bytes
    let b0 = sectors as u8;
    let b1 = (first_sector & 0xFF) as u8;
    let b2 = ((first_sector >> 8) & 0xFF) as u8;
    let b3 = ((first_sector >> 16) & 0xFF) as u8;
    let b4 = 0xE0u8
        | (((device & 1) << 4) as u8)
        | ((first_sector >> 24) & 0x0F) as u8;

    // 4. Command byte
    let b5 = if sectors == 1 {
        if dirty { 0x30u8 } else { 0x20u8 }
    } else {
        if dirty { 0xC5u8 } else { 0xC4u8 }
    };

    // 5. Return result
    Ok([b0, b1, b2, b3, b4, b5])
}
```

> ✅ No `unsafe`, no external calls. All arithmetic is checked by `wrapping_mul`.  
> ⚠️ **Note**: `sectors == 1` is compared as `u32` → safe.

--- 

Ready for second pass to flesh out or adapt.
