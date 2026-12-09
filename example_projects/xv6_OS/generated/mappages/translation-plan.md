**Translation Brief #1: `mappages` (x86 kernel C → Rust)**  
*Prepared for second-pass implementation*  

---

### 1. **C Behavior to Preserve (from `vm.c` xv6)**  
- **Function signature (C):**  
  ```c
  int mappages(pagetable_t pt, void *va, uint size, uint pa, int perm);
  ```  
  → *But per your requirement, we abstract away the page table (`pt`) and physical address (`pa`)*; only the virtual address range matters here.  
- **Input semantics:**  
  - `va`: virtual address (start of region).  
  - `size`: size in bytes (0 is allowed; yields empty range).  
- **Output semantics (per your spec):**  
  - Return **first** and **last page base addresses** (both *inclusive*), as `u32`.  
  - `first = va & ~0xFFF` (round down to 4096-byte boundary).  
  - `last = (va + size - 1) & ~0xFFF` (round down the *last address in the region*).  
- **Wrapping arithmetic:**  
  - `va + size - 1` must use 32-bit *wrapping* (i.e., `wrapping_add`, `wrapping_sub`).  
  - Example: `va = 0xFFFFF000`, `size = 0x2000` → `last = (0xFFFFF000 + 0x2000 - 1) & ~0xFFF = 0x00000FFF` (wraps to next page).  
- **Edge cases:**  
  - `size == 0`: `first = va & ~0xFFF`, `last = (va - 1) & ~0xFFF`. If `va == 0`, then `last = 0xFFFFF000` (i.e., last page in 4 GiB address space).  
  - Region crossing `0x100000000` (4 GiB boundary): handled by wrapping.  
- **What `mappages` *does not* do here (adapter responsibility):**  
  - No page-table manipulation (C code does this externally).  
  - No permission checking or validation (handled by caller/adapter).  
  - No allocation or side effects—pure range calculation.

---

### 2. **Rust Contract & Guarantees**  
- **Signature:**  
  ```rust
  pub fn mappages(va: u32, size: u32) -> (u32, u32)
  ```  
- **Return semantics:**  
  - `(first_page_base, last_page_base)` where:  
    - `first_page_base = va & !0xFFF`  
    - `last_page_base = ((va.wrapping_add(size)).wrapping_sub(1)) & !0xFFF`  
  - **Inclusive range:** Pages `[first_page_base, last_page_base]` in 4096-byte increments.  
- **Bounds & overflow safety:**  
  - All arithmetic is `u32::wrapping_*`.  
  - No panics on overflow (matches C’s 32-bit wrap).  
- **Ownership/permissions:**  
  - Pure function; no mutation, no `unsafe` needed *in this function*.  
  - `unsafe` may be required *only* at call sites (e.g., accessing page tables), not here.

---

### 3. **Control-Flow Steps**  
1. **Round `va` down to page boundary**  
   ```rust
   let first = va & !0xFFFu32;  // same as va & 0xFFFF_F000
   ```  
2. **Compute last virtual address in region**  
   ```rust
   let last_va = va.wrapping_add(size).wrapping_sub(1);
   ```  
3. **Round `last_va` down to page boundary**  
   ```rust
   let last = last_va & !0xFFFu32;
   ```  
4. **Return `(first, last)`**

---

### 4. **Edge Case Handling (Verified by Arithmetic)**  
| Input (`va`, `size`) | `first` | `last` | Explanation |  
|----------------------|---------|--------|-------------|  
| `(0x1000, 0)`        | `0x1000` | `0x0`  | `0x1000 - 1 = 0xFFF → 0x0` (empty range: last < first is valid) |  
| `(0xFFF, 1)`         | `0x0`   | `0x0`  | Spans 1 byte → covers page 0 |  
| `(0xFFFFF000, 0x2000)` | `0xFFFFF000` | `0x0` | Wraps: `0xFFFFF000 + 0x2000 - 1 = 0x100000FFF → wraps to 0xFFF → page 0` |  
| `(0, 0)`             | `0x0`   | `0xFFFFF000` | Empty range at top of address space |  
| `(0xFFFFF000, 0)`    | `0xFFFFF000` | `0xFFFFF000` | 1-byte region starting at page boundary |  

> ✅ All cases covered by `wrapping_*` + bitwise mask.

---

### 5. **Adapter vs. Generated Function Responsibilities**  
| Responsibility | Who Handles? |  
|----------------|--------------|  
| Page-table entry updates | **Adapter** (C code calls `mappages` and *uses* returned range to drive PTE writes) |  
| Permission/permission bits | **Adapter** (caller supplies `perm`, but `mappages` ignores it here) |  
| Validating `size`/`va` bounds | **Adapter** (e.g., check for kernel/user separation) |  
| Pure range calculation (this function) | ✅ **Generated function only** |  

---

### 6. **Typed Skeleton (Ready for Second Pass)**  
```rust
/// Returns the first and last page bases (inclusive) covered by the virtual region [va, va+size).
/// Uses 32-bit wrapping arithmetic; handles wraparound at 4 GiB.
pub fn mappages(va: u32, size: u32) -> (u32, u32) {
    // Step 1: Round va down to page boundary
    let first = /* TODO */;
    
    // Step 2: Compute last virtual address in region (wrapping)
    let last_va = /* TODO */;
    
    // Step 3: Round last_va down to page boundary
    let last = /* TODO */;
    
    // Step 4: Return inclusive page range
    (first, last)
}
```

> 🔑 **Second-pass inputs:** You will replace `/* TODO */` with the exact expressions per the control-flow steps above. No further adaptation needed.
