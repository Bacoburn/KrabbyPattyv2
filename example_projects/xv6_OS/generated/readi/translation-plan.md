**Translation Brief #1: `readi` and `transfer_inode_blocks`**

---

### **1. Overall Contract & Responsibilities**

| Component | Responsibility |
|----------|----------------|
| **Caller (kernel adapter)** | • Holds inode lock (via `ip->lock`) <br> • Provides `transfer` callback that maps logical block → physical block, accesses buffer cache, and copies bytes into caller’s buffer <br> • Does **not** perform I/O bounds or overflow checks — those are `readi`’s responsibility |
| **`readi` (public)** | Validates `offset`/`count` against `size`, clamps read, and invokes `transfer_inode_blocks`. Returns clamped count or `-1`. <br> Must preserve **exact C semantics** for error cases (overflow, out-of-range) |
| **`transfer_inode_blocks` (helper)** | Implements block-wise iteration logic for reading. Does **not** validate inputs — caller ensures `offset + count` ≤ `size`, no overflow, `block_size > 0`. |

> ✅ **Key invariant**: `transfer_inode_blocks` is reused by `writei`; its behavior must be deterministic and side-effect-free *except* for its `transfer` callback.

---

### **2. `readi` Signature & Validation Logic**

```rust
pub fn readi(
    size: u32,         // ip->size (file size in bytes)
    offset: u32,       // off (starting offset)
    count: u32,        // n (requested byte count)
    block_size: u32,   // BSIZE (e.g., 512 or 4096)
    mut transfer: impl FnMut(u32, u32), // (dst_offset, length)
) -> i32
```

#### **Validation & Clamping Steps (in order)**

1. **Check if `offset > size`**  
   → Return `-1`.

2. **Check for `count` overflow on `offset + count`**  
   Use `checked_add`: if `offset.checked_add(count).is_none()`, return `-1`.  
   *(Note: C does `off + n < off`; Rust equivalent: overflow check)*

3. **Clamp `count` to remaining bytes: `size - offset`**  
   Let `remaining = size.saturating_sub(offset)`.  
   If `count > remaining`, set `count = remaining`.  
   *(No need for overflow guard here: `remaining ≤ u32::MAX`, and `count ≤ u32::MAX` already.)*

4. **Invoke `transfer_inode_blocks` with validated `offset`, `count`, `block_size`, `transfer`**  
   → *No return value needed from helper*; result is side-effect via `transfer`.

5. **Return clamped `count as i32`**

> ✅ **Edge cases covered**:  
> - `offset == size` → `count = 0` → no `transfer` calls → returns `0`  
> - `count == 0` → skip validation clamp (still valid), no callbacks → returns `0`  
> - `offset + count == size + 1` → overflow → `-1`  
> - `block_size == 0` → *not checked in `readi`; caller guarantees `block_size > 0`*  
> - `count` huge, but `remaining` small → clamped correctly  

---

### **3. `transfer_inode_blocks` Signature & Logic**

```rust
pub fn transfer_inode_blocks(
    mut offset: u32,
    mut count: u32,
    block_size: u32,
    mut transfer: impl FnMut(u32, u32), // (dst_offset_in_buffer, length)
)
```

#### **Loop Semantics (x86 `for(tot=0; tot<n; ...)`) in Rust**

1. Initialize `copied: u32 = 0`. *(We track via `count` decay: `count -= length`)*
2. While `count > 0`:
   - Compute `pos_in_block = (offset + copied) % block_size`  
     *(use `wrapping_rem` to avoid division by zero — but caller guarantees `block_size > 0`)*
   - `length = min(count, block_size - pos_in_block)`  
     → Use `count.min(block_size - pos_in_block)`
   - Call `transfer(copied, length)`
   - `copied += length`
   - `count -= length`
3. Exit. *(No return; side-effect only via `transfer`)*

> ✅ **Precision example**:  
> `offset=6, count=7, block_size=4` → `pos_in_block = 6 % 4 = 2`  
> - Iter 1: `length = min(7, 4-2=2)` → `transfer(0, 2)` → copied=2  
> - Iter 2: `pos_in_block = (6+2)%4 = 0` → `length = min(5, 4-0=4)` → `transfer(2, 4)` → copied=6  
> - Iter 3: `pos_in_block = (6+6)%4 = 4%4=0` → `length = min(1, 4)` → `transfer(6, 1)`  
> *(Matches spec: `(0,2)`, `(2,4)`, `(6,1)`)*

#### **Edge Cases**
- `count == 0` → loop never runs → no `transfer` calls  
- `block_size == 1` → each block = 1 byte → `length` always = 1  
- `offset % block_size == 0` and `count % block_size == 0` → exact block boundaries  
- `block_size > u32::MAX - block_size` impossible (u32 math, but `block_size > 0`, so `block_size - pos_in_block` safe via `sub` overflow check *only if `pos_in_block <= block_size`*, which holds since `pos_in_block < block_size` by definition of modulo)

> ⚠️ **Critical**: `block_size - pos_in_block` is safe because `pos_in_block = (offset + copied) % block_size ∈ [0, block_size-1]`, so subtraction never underflows.

---

### **4. Typed Skeleton (for second pass)**

```rust
use core::cmp::min;

pub fn readi(
    size: u32,
    offset: u32,
    count: u32,
    block_size: u32,
    mut transfer: impl FnMut(u32, u32),
) -> i32 {
    // Step 1: offset > size?
    if offset > size {
        return -1;
    }

    // Step 2: overflow check on offset + count
    if offset.checked_add(count).is_none() {
        return -1;
    }

    // Step 3: clamp count to size - offset
    let remaining = size.saturating_sub(offset);
    let mut count = if count > remaining { remaining } else { count };

    // Step 4: invoke helper (with validated inputs)
    transfer_inode_blocks(offset, count, block_size, |dst_off, len| {
        transfer(dst_off, len);
    });

    // Step 5: return clamped count
    count as i32
}

pub fn transfer_inode_blocks(
    offset: u32,
    mut count: u32,
    block_size: u32,
    mut transfer: impl FnMut(u32, u32),
) {
    // Loop invariant: count >= 0 (u32)
    let mut copied: u32 = 0;

    // TODO: implement while loop with modular arithmetic
}
```

---

### **5. Key Contracts Recap**

| Input | Expected by `transfer_inode_blocks` | Checked in `readi`? |
|-------|--------------------------------------|---------------------|
| `block_size > 0` | Required for `%` & subtraction safety | ❌ (caller guarantees) |
| `offset + count ≤ size` (no overflow) | Required for correctness | ✅ (`readi` does it) |
| `offset ≤ size` | Required for clamp to be non-negative | ✅ (`offset > size` early exit) |
| `count ≥ 0` (u32) | Always true | ✅ (type system) |

---

**Next Step**: Implement `transfer_inode_blocks` body in the second pass using the loop spec and `copied` tracking. Do *not* modify the `readi` skeleton unless a correctness gap is found.
