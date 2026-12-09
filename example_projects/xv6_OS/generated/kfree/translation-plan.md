**Translation Brief: `kfree` (C → Rust)**  
*Prepared for second-pass implementation of xv6-style kernel memory deallocation.*

---

### **1. Control-Flow Steps (Exact Sequence)**

1. **Check alignment**:  
   `address % page_size == 0`  
   → If false, return `false`.

2. **Check lower bound (kernel region)**:  
   `address >= kernel_end`  
   → If false, return `false`.

3. **Check upper bound (physical memory ceiling)**:  
   Compute `offset = address.wrapping_sub(kernel_base)`  
   → If `offset >= physical_top`, return `false`.

4. **Validate non-wrap in offset computation**:  
   *(Redundant with step 3? No — C uses unsigned wrap, but we must ensure `offset` is *defined* and meaningful. Since Rust’s `wrapping_sub` is well-defined for all `u32`, no extra check is needed beyond step 3.)*

5. **Perform side effects (kernel responsibility)**:  
   - Mark the page at `address` as free (e.g., update page table/heap metadata).  
   - Retain original locking semantics (e.g., acquire/release `kmem.lock`).  
   *(This is handled by the *kernel adapter*, not the generated function.)*

6. **Return `true` on success**.

---

### **2. Exact Signature & Constraints**

- **Function**: `pub fn kfree(…)`  
- **Parameters** (all `u32`, 32-bit unsigned):  
  - `address: u32` — candidate physical address to free  
  - `kernel_end: u32` — lower bound of kernel region (inclusive)  
  - `kernel_base: u32` — base of kernel physical mapping  
  - `physical_top: u32` — physical memory ceiling (exclusive upper bound)  
  - `page_size: u32` — page size (> 0, guaranteed by caller)  

- **Return type**: `bool`  
  - `true` iff `address` is valid and successfully freed  
  - `false` iff validation fails (no side effects taken)  

---

### **3. C Behavior to Preserve**

- **Alignment**: C checks `address & (page_size - 1) == 0`.  
  → Rust uses `address % page_size == 0` (or `address & (page_size - 1) == 0` if `page_size` is power-of-two; *guaranteed? Yes — page sizes are powers of two in xv6*).

- **Bounds**:  
  - `address >= kernel_end` (valid region for kernel heap)  
  - `address - kernel_base < physical_top` (using unsigned wrap; i.e., `offset < physical_top`)  

- **Locking**:  
  - The *underlying kernel memory allocator* (e.g., `kfree` in `kmalloc.c`) handles locking.  
  → Rust implementation *must not* handle locking — just validate + defer side effects.

- **Edge Cases**:  
  - `page_size = 0` — *cannot occur* (contract guarantees `> 0`).  
  - `address = 0xFFFFFFFF`, `kernel_base = 0xFFFF0000`, `physical_top = 0x10000` → `offset = 0xFFFF` → valid if `< physical_top`.  
  - `address < kernel_end` → invalid.  
  - `address` unaligned → invalid.  
  - `address - kernel_base >= physical_top` → invalid.  
  - `address = kernel_end - 1` → invalid (strictly below `kernel_end` for *use*, but `>= kernel_end` for *valid*; `kernel_end` itself is valid).

---

### **4. Ownership & Safety Rules**

- **No ownership transfer**: `address` is a *physical address*, not a Rust pointer.  
- **No unsafe in caller**: Validation logic is `unsafe`-free (bounds checks are safe in Rust).  
- **Side effects are external**: After validation, `kfree` delegates to kernel adapter (e.g., `unsafe extern "C" fn(kaddr: u32)`), which is responsible for memory safety.

---

### **5. Responsibility Split**

| Component              | Responsibility                                                                 |
|------------------------|--------------------------------------------------------------------------------|
| **Generated `kfree`**  | Pure validation: check alignment, `address >= kernel_end`, `offset < physical_top`. Return `bool`. |
| **Kernel Adapter**     | Acquire lock, invalidate page (e.g., zero PTE), insert into free list, release lock. `unsafe`. |
| **Caller (e.g., `freerange`)** | Ensures `page_size > 0`, passes correct bounds, handles allocation tracking. |

---

### **6. Typed Skeleton (to fill in second pass)**

```rust
pub fn kfree(
    address: u32,
    kernel_end: u32,
    kernel_base: u32,
    physical_top: u32,
    page_size: u32,
) -> bool {
    // Step 1: alignment (assume page_size is power of two; use & or %)
    // Step 2: address >= kernel_end
    // Step 3: address.wrapping_sub(kernel_base) < physical_top

    // If all checks pass:
    //   unsafe { kernel_adapter::kfree_impl(address) }
    //   (adapter returns () or result; we return true)
    
    // Otherwise: return false
}
```

*Note: Implementation of validation logic in `// Steps 1–3` is left for second pass.*
