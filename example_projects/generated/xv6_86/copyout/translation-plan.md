**Translation Brief: `copyout` (xv6 x86 kernel → Rust)**  
*Reference: xv6 `copyout()` in `vm.c` (simplified x86, 32-bit virtual addressing, 4 KiB pages)*

---

### 1. **Control-flow Steps**
1. **Validate inputs**:  
   - If `remaining == 0`, return `(0, 0, 0)` immediately.  
2. **Compute page base and offset**:  
   - Page base = `va & !0xFFF` (round `va` down to 4096).  
   - Offset = `va & 0xFFF` (bitwise `va % 4096`, or `va % PGSIZE`).  
3. **Compute room left in page**:  
   - `room = PGSIZE - offset` (where `PGSIZE = 4096`).  
4. **Clamp length**:  
   - `len = min(remaining, room)`.  
5. **Return**:  
   - `(page_base, offset, len)`.  

> **Note**: xv6’s `copyout` normally validates permissions/physical mapping, but this brief assumes *address translation is handled externally*; this function is *purely index/length calculation* for the caller’s subsequent `memcpy`. The adapter (e.g., `copyout` wrapper) is responsible for checking permissions, Page Table Entries (PTEs), and actual memory copy.

---

### 2. **Rust Signature & Contract**
```rust
pub fn copyout(va: u32, remaining: u32) -> (u32, u32, u32)
```
- **Input**:  
  - `va`: `u32` — virtual address (user or kernel space, but *assumed valid* by caller).  
  - `remaining`: `u32` — number of bytes to copy.  
- **Output tuple**:  
  - `u32`: Destination **page base** (aligned to `0x1000`).  
  - `u32`: **Offset** within that page (0 ≤ offset < 4096).  
  - `u32`: **Copy length** (0 ≤ len ≤ 4096, ≤ `remaining`).  

- **Integer widths**: All values `u32` (x86 32-bit addressing).  
- **Bounds & safety**:  
  - No panics on normal inputs.  
  - `offset ∈ [0, 4095]`, `len ∈ [0, min(remaining, 4096)]`.  
  - `remaining == 0` → `len == 0`, `page_base` and `offset` *may be zero* (per spec: `(0,0,0)`).  
- **Ownership**: Pure function; no side effects, no allocations, no borrowing.

---

### 3. **C Behavior to Preserve**
- Matches xv6’s semantics (simplified):
  ```c
  // PGSIZE = 4096
  uint32_t page = va & ~(PGSIZE - 1);
  uint32_t off  = va & (PGSIZE - 1);
  uint32_t room = PGSIZE - off;
  uint32_t len  = (remaining < room) ? remaining : room;
  return (page, off, len);
  ```
- For `remaining == 0`: Return `(0, 0, 0)` — *do not compute page/offset* (avoids division/overflow edge cases, matches C).  
- Assumes `PGSIZE` = `4096`, `PGMASK` = `0xFFFFF000`, `PGSHIFT` = `12`.  

---

### 4. **Edge Cases & Checks**
| Case                     | Expected Behavior                                     |
|--------------------------|-------------------------------------------------------|
| `remaining == 0`         | `(0, 0, 0)` — *no page lookup/offset calculation*   |
| `va` page-aligned        | `offset == 0`, `len == min(remaining, 4096)`        |
| `va = 0xFFFFF000` (last page start) | `room == 4096`, `len == min(remaining, 4096)` |
| `va` near `0xFFFFFFFF`   | `room = 0xFFFFFFFF - 0xFFFFF000 + 1 = 0x1000` (safe) |
| `remaining > 0xFFFFFFFF` | Impossible — `u32` max = `0xFFFFFFFF`, so clamped by type |

> **Note**: No checks for *kernel/user mapping*, *PTE presence*, or *write permissions* — handled by adapter/caller.

---

### 5. **Responsibility Split**
| Responsibility                   | Handled By                          |
|----------------------------------|-------------------------------------|
| Virtual address → page mapping  | **Adapter/Caller** (e.g., `kpgdir` traversal, PTE lookup) |
| Physical address resolution      | **Adapter/Caller**                   |
| Memory copy (actual byte copy)  | **Adapter/Caller** (after getting `(base, off, len)`) |
| This function (`copyout`)       | **Pure index calculation only**      |

---

### 6. **Typed Skeleton (Body Left for Second Pass)**
```rust
pub fn copyout(va: u32, remaining: u32) -> (u32, u32, u32) {
    // TODO: Implement control-flow and return tuple
    unimplemented!()
}
```

*— Ready for second-pass implementation.*
