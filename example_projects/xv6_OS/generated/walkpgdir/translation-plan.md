**Translation Brief: `walkpgdir` (xv6 x86 kernel)**  
*Goal: Produce a safe, typed Rust equivalent of xv6’s `walkpgdir` function, preserving semantics while enforcing Rust’s ownership and safety guarantees.*

---

### 1. **C Behavior to Preserve**
- **Function**: `walkpgdir` (typically defined in `mmu.c` of xv6).
- **Signature (C)**: `static pte_t* walkpgdir(pde_t *pgdir, void *va, int alloc);`
- **Purpose**: Translate a virtual address `va` into its corresponding page table entry (PTE) pointer, optionally allocating intermediate page tables if `alloc != 0`.
- **Key operations**:
  - Extract directory index: `pd_index = (va >> 22) & 0x3FF` (bits 31..22).
  - Extract page table index: `pt_index = (va >> 12) & 0x3FF` (bits 21..12).
  - Validate that the page directory entry (PDE) exists (or allocate a page table if `alloc` is set).
  - Return pointer to the PTE (or `NULL` if allocation fails and `alloc == 0`).

> ⚠️ **Note**: In xv6, `walkpgdir` *does* perform allocation. However, per your spec *for this translation*, we are **only computing the indices**, not performing the walk or allocation. The C contract for *index extraction* is:  
> **Return `(pd_index, pt_index)` as a tuple `(u32, u32)`**, where:
> - `pd_index = (va >> 22) & 0x3FF`  
> - `pt_index = (va >> 12) & 0x3FF`  
> - Both indices are 10-bit values (`0x000..0x3FF`), encoded in the lower 10 bits of a `u32`.

---

### 2. **Rust Signature & Contract**
```rust
/// Returns (directory index, table index) for the given virtual address.
/// Both indices are 10-bit values (0..=1023), stored in the low bits of u32.
/// Panics if `va` is not a valid 32-bit virtual address (i.e., no panic needed for 32-bit, but safe usage assumed).
pub fn walkpgdir(va: u32) -> (u32, u32) {
    // Body provided in second pass.
}
```
- **Input**: `va: u32` — virtual address (32-bit unsigned).
- **Output**: `(u32, u32)`  
  - First component: directory index (`pd_index`) — bits 31..22 → shift right by 22, mask `0x3FF`.  
  - Second component: table index (`pt_index`) — bits 21..12 → shift right by 12, mask `0x3FF`.
- **No allocation, no MMU register access**: Pure function for *index calculation* only.

---

### 3. **Integer Widths & Bounds**
| Component       | Bits     | Shift | Mask    | Type | Range        |
|-----------------|----------|-------|---------|------|--------------|
| `pd_index`      | 31..22   | `>>22`| `0x3FF`| `u32`| `0..=1023`   |
| `pt_index`      | 21..12   | `>>12`| `0x3FF`| `u32`| `0..=1023`   |

> ✅ Both indices fit in 10 bits, so masking is safe and redundant (but explicit for clarity & correctness).

---

### 4. **Rust Safety Rules**
- **No unsafe code needed** in the body (pure arithmetic).
- **Ownership**: `va` is borrowed immutably (by value — no ownership transfer).
- **Bounds checking**: Not required at runtime for correctness (x86-32 guarantees 32-bit `va`), but assert for sanity (optional):
  - No need to check for overflow (shift/mask of `u32` is defined).
  - Mask `0x3FF` is redundant *after* `>>22` or `>>12`, but including it documents intent and guards against future misreads.

---

### 5. **Edge Cases to Check (for second-pass implementation)**
| Case                     | Expected `pd_index`, `pt_index` | Reason |
|--------------------------|----------------------------------|--------|
| `va = 0x0000_0000`       | `(0, 0)`                        | Lowest address |
| `va = 0x003F_FFFF`       | `(0, 1023)`                     | End of 1st 4 MiB region |
| `va = 0x0040_0000`       | `(1, 0)`                        | Start of 2nd 4 MiB region |
| `va = 0xFFC0_0000`       | `(1023, 0)`                     | Last PDE (top of direct map) |
| `va = 0xFFC0_0FFF`       | `(1023, 255)`                   | Last 4 KiB in 1st PT of last PDE |
| `va = 0xFFFF_FFFF`       | `(1023, 1023)`                  | Highest virtual address |

> ✅ All addresses are valid in x86 32-bit mode (no need for `!is_user` checks here — this function is address-agnostic).

---

### 6. **Responsibility Split**
| Responsibility                   | Handled by `walkpgdir`? | Notes |
|----------------------------------|-------------------------|-------|
| Index extraction (pd_index, pt_index) | ✅ Yes | Core contract |
| Page table allocation            | ❌ No | Delegated to kernel adapter (e.g., `alloc_pagetable()`) |
| Directory entry validation       | ❌ No | Delegated to caller or adapter |
| NULL/invalid pointer return      | ❌ No | Not applicable — this function returns indices, not pointers |
| Physical address translation     | ❌ No | Outside scope |

---

### 7. **Typed Skeleton (for second pass)**
```rust
pub fn walkpgdir(va: u32) -> (u32, u32) {
    // TODO: Extract pd_index = (va >> 22) & 0x3FF
    // TODO: Extract pt_index = (va >> 12) & 0x3FF
    // TODO: Return (pd_index, pt_index)
}
```

> ✅ **Ready for second-pass implementation.**  
> Ensure: no `unsafe`, no hidden state, pure function.  
> **No external dependencies required** — only `u32` arithmetic.

Let me know when you'd like to proceed to the implementation pass.
