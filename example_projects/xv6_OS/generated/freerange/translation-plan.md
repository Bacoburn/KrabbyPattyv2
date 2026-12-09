**Translation Brief for `freerange` (C-to-Rust)**  
*Target: Small, sound, no-std Rust kernel function; no external dependencies.*

---

### **1. Control-Flow Steps**

1. **Validate `page_size`**:  
   - If `page_size == 0`, return `None`.  
   - If `page_size` is *not* a power of two, return `None`.  
     *(Per contract: “page size is a positive power of two” — but C caller *may* violate, so defend robustly.)*

2. **Round `start` upward to alignment**:  
   - Compute `mask = page_size - 1`.  
   - If `start & mask == 0`, then `first_aligned = start`.  
   - Else `first_aligned = (start + mask) & !mask`.  
   - **Overflow check**: If `(start + mask) < start`, i.e., addition overflowed → `return None`.

3. **Check validity of resulting range**:  
   - If `first_aligned >= end`, return `None`.  
     *(No full page fits in [first_aligned, end).)*

4. **Compute number of pages**:  
   - `num_pages = (end - first_aligned) / page_size`.  
   - Safe because `end > first_aligned` and both are multiples of `page_size` (or `end - first_aligned` divisible by `page_size` by construction).

5. **Return result**:  
   - `Some((first_aligned, num_pages))`.  
   - Ensure return types are `u32` throughout.

---

### **2. Exact Signature & Types**

- **Function**:  
  ```rust
  pub fn freerange(start: u32, end: u32, page_size: u32) -> Option<(u32, u32)>
  ```

- **Integer widths**: All `u32` (matches xv6’s `uint` / `uintptr_t` for 32-bit x86).

- **Bounds & ownership rules**:  
  - Pure function: no side effects, no allocation, no mutation.  
  - No unsafe blocks *needed* if using checked arithmetic (see below).  
  - `start` and `end` are *exclusive at `end`* — convention preserved from C: `[start, end)`.  
  - Input ranges may be invalid (e.g., `start > end`, `end < page_size`); function must handle gracefully.

---

### **3. C Behavior to Preserve**

- Matches the xv6 `freerange()` semantics:  
  - Rounds start up to next page boundary (aligned address).  
  - Excludes partial page at end.  
  - Returns `(first_page_addr, num_pages)` — same as described.  
  - *Assumes* `end >= start` in caller, but robustness requires handling `start > end` → `None`.  
  - Does *not* actually free memory (that’s the caller’s job per contract: “C frees the planned pages…”).

---

### **4. Edge Cases to Check**

| Case | Expected | Rationale |
|------|----------|-----------|
| `page_size == 0` | `None` | Invalid page size (not positive). |
| `page_size & (page_size - 1) != 0` | `None` | Not power of two. |
| `start + (page_size - 1)` overflows `u32` | `None` | Cannot compute aligned start. |
| `first_aligned >= end` | `None` | No full page fits. |
| `start == end` | `None` | Empty range. |
| `start` already aligned | Use `start` (no rounding up needed). | Correct behavior per spec. |
| `end` exactly aligned to `first_aligned + n*page_size` | Include full `n` pages. | Valid case; `(end - first_aligned)` divisible by `page_size`. |

---

### **5. Responsibility Split**

| Responsibility | Handled by Generated Function? | Notes |
|----------------|-------------------------------|-------|
| Argument validation (`page_size` power-of-two, overflow checks) | ✅ Yes | Must be explicit. |
| Rounding logic (ceil to alignment) | ✅ Yes | Use safe arithmetic. |
| Range emptiness checks (`first_aligned < end`) | ✅ Yes | |
| Returning `(addr, num_pages)` | ✅ Yes | Type `Option<(u32, u32)>`. |
| Actually freeing memory / manipulating physical page tables | ❌ No | Caller responsibility (per contract). |
| Multi-thread safety / locking | ❌ No | Not required in `freerange`; assumes caller handles concurrency. |
| Signalling errors via panic/`debug_assert!` | ❌ No | Must return `None`, not panic. |

---

### **6. Typed Skeleton (Body Left for Second Pass)**

```rust
pub fn freerange(start: u32, end: u32, page_size: u32) -> Option<(u32, u32)> {
    // Step 1: Validate page_size
    if page_size == 0 || (page_size & (page_size - 1)) != 0 {
        return None;
    }

    // Step 2: Compute aligned start (with overflow check)
    let mask = page_size - 1;
    // TODO: use checked arithmetic to avoid overflow
    // let first_aligned = ...?;

    // Step 3: Check if range is valid after rounding
    // if first_aligned >= end { return None; }

    // Step 4: Compute num_pages
    // let num_pages = ...;

    // Step 5: Return result
    // Some((first_aligned, num_pages))
}
```

> ✅ Ready for second pass to fill in with safe, checked arithmetic and finalize control flow.
