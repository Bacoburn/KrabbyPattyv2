**Translation Brief: `allocproc` (C → Rust)**  
*Version: 1.0 | Target: x86-64 kernel environment (no heap, minimal std)*

---

### **1. Control-Flow Steps**  
1. **Early-exit on zero slots**: If `slots == 0`, return `None` immediately.  
2. **Iterate from `0` up to `slots - 1` (ascending)**:  
   - For each `i ∈ [0, slots)`, call `unused(i)` (a mutable closure provided by caller).  
   - If `unused(i)` returns `false`, continue to next index.  
   - If `unused(i)` returns `true`, **break iteration** and return `Some(i)` as the allocated slot.  
3. **No free slot found**: If the loop completes without returning, return `None`.  
4. **Responsibility boundary**:  
   - *Caller* (kernel adapter) ensures:  
     - `slots ≤ usize::MAX`,  
     - `unused` closure is side-effect free (no panic/panic-unwind across FFI),  
     - On success: caller atomically marks slot `i` as used and initializes its kernel stack.  
   - *This function* does **not**:  
     - Access global state,  
     - Mutate memory,  
     - Allocate/deallocate,  
     - Lock/unlock.  

---

### **2. Function Signature**  
```rust
pub fn allocproc(
    slots: usize, 
    mut unused: impl FnMut(usize) -> bool,
) -> Option<usize>
```  
- **Parameter `slots`**: `usize` (platform word size: 64-bit on x86-64).  
- **Parameter `unused`**: Closure returning `bool` (`true` = slot is **unused**, `false` = used).  
- **Return type**: `Option<usize>` (empty if no free slot).  

---

### **3. Integer & Bounds Rules**  
- `slots` is guaranteed non-negative and ≤ `usize::MAX`.  
- Loop index `i` is `usize` (width = platform pointer width).  
- **Bounds check**: `i` strictly satisfies `0 ≤ i < slots`.  
- **No overflow risk**: Loop terminates at `slots - 1`; no increment beyond `slots`.  

---

### **4. Ownership & Safety**  
- **No heap/FFI**: Pure computation (no `unsafe` body needed).  
- **Closure usage**:  
  - `unused` may be called 0 to `slots` times.  
  - Closure is invoked **at most once per index** (in order).  
- **No mutation**: All inputs are `Copy`/`FnMut`-compatible; function is `no_std`-compliant.  

---

### **5. Edge Cases to Preserve**  
| Case                        | C Behavior                          | Rust Handling                     |  
|-----------------------------|-------------------------------------|-----------------------------------|  
| `slots == 0`                | Returns `NULL` (or `-1` cast)      | Return `None` immediately        |  
| All slots used              | `for` loop exhausts indices         | Loop exits → `None`              |  
| First slot (`i=0`) unused   | Returns `0`                         | `unused(0) == true` → `Some(0)` |  
| Last slot (`i=slots-1`) unused | After checking all prior slots, returns `Some(slots-1)` | Loop completes → `Some(slots-1)` |  
| Closure panics              | Undefined (C doesn’t guarantee unwind) | **Explicitly disallowed**; caller must ensure `panic = abort` |  

---

### **6. Typed Skeleton (Body Omitted)**  
```rust
pub fn allocproc(
    slots: usize,
    mut unused: impl FnMut(usize) -> bool,
) -> Option<usize> {
    // [0] Early exit for zero slots
    // [1] Iterate i from 0 to slots - 1
    //     [a] If unused(i) returns true → return Some(i)
    // [2] If loop ends → return None
}
```

> **Note**: Kernel adapter is responsible for:  
> - Acquiring/releasing the process-table lock,  
> - Initializing the returned slot’s kernel stack & PCB,  
> - Defining `unused` closure (e.g., checking `proc_table[i].state == UNUSED`).  
>   
> **This function is pure logic only** — it *must not* interact with hardware, global state, or side effects.
