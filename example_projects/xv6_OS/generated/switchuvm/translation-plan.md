**Translation Brief #1: `switchuvm` — C-to-Rust Contract & Skeleton**

---

**1. Source of Truth**  
Reference C function (conceptual, per xv6’s `switchuvm` semantics):  
```c
// Pseudocode for context; actual C may be in trap.c or proc.c
void switchuvm(struct proc *p) {
  if (p == 0) return;
  pushcli(); // disable interrupts
  lcr3(p->pgdir);  // load page directory
  // ... (rest: TSS update, popcli, etc.) ...
}
```
But per your spec, **we are *only* translating the *control-flow and arithmetic logic* of the *pre-switch state validation and address computation* — not the full xv6 kernel setup.**

---

**2. Control-Flow Steps (Strict Order)**  
Execute these checks in *exact order*; short-circuit on first failure.

1. **Process Present?**  
   - If `has_process == false`, return `Err(1)`  
2. **Kernel Stack Valid?**  
   - If `kernel_stack == 0`, return `Err(2)`  
3. **Page Directory Valid?**  
   - If `page_directory == 0`, return `Err(3)`  

If all pass:  
4. Compute:  
   - `stack_top = kernel_stack.wrapping_add(stack_size)`  
   - `phys_pd = page_directory.wrapping_sub(kernel_base)`  
5. Return `Ok((stack_top, phys_pd))`

---

**3. Type & Encoding Rules**  
| Parameter / Return | Type      | Width | Ownership / Mutability | Constraints |
|--------------------|-----------|-------|------------------------|-------------|
| `has_process`      | `bool`    | 1-bit (Rust) | `Copy`, non-owning | Interpreted as `0`/`1` |
| `kernel_stack`     | `u32`     | 32-bit | `Copy`, non-owning | Physical address (may be 0 only when invalid) |
| `page_directory`   | `u32`     | 32-bit | `Copy`, non-owning | Physical address (must be non-0 for valid pagetables) |
| `stack_size`       | `u32`     | 32-bit | `Copy`, non-owning | Size of kernel stack (e.g., `KSTKSIZE`) |
| `kernel_base`      | `u32`     | 32-bit | `Copy`, non-owning | Virtual base for kernel mapping (e.g., `KERNBASE`) |
| **Return** `Ok`    | `(u32, u32)` | 2×32-bit | Owned tuple | `(stack_top, phys_pd)` |
| **Return** `Err`   | `i32`     | 32-bit | `Copy`, non-owning | Negative error code (but positive in spec: `1`, `2`, `3`) |

> ✅ Use **`wrapping_add`** and **`wrapping_sub`** always — no panic/overflow on 32-bit wrap. xv6 expects wraparound semantics for addresses.

---

**4. Bounds & Safety**  
- No heap allocation; pure arithmetic + conditionals.  
- `Result` is used for error propagation (Rust idiomatic).  
- Input *semantics* (e.g., “valid page directory ≠ 0”) are enforced by the *checks*, not runtime panics.  
- **Critical**: Do *not* call `lcr3`, `pushcli`, or perform I/O. Those belong to the *adapter* (see §6).

---

**5. Edge Cases to Preserve**  
| Case | Input | Expected Output | Reason |
|------|-------|-----------------|--------|
| No process | `has_process = false` | `Err(1)` | Invalid state |
| Zero kernel stack | `kernel_stack = 0` | `Err(2)` | Unusable stack pointer |
| Zero page directory | `page_directory = 0` | `Err(3)` | No pagetables |
| Stack size = 0 | `stack_size = 0` | `(kernel_stack, page_directory - kernel_base)` | Valid: stack top = base |
| `kernel_base > page_directory` | e.g. `0x10000000 > 0x8000000` | `(kernel_stack + stack_size, wraparound pd)` | x86 physical addresses can wrap (e.g., >4GB wrap) — use `wrapping_sub` |

---

**6. Responsibility Boundaries**  

| Responsibility | Handled by *Generated Function*? | Handled by *Kernel Adapter*? |
|----------------|----------------------------------|------------------------------|
| Validate `has_process`, `kernel_stack`, `page_directory` | ✅ Yes | — |
| Perform `wrapping_add` / `wrapping_sub` | ✅ Yes | — |
| Return `Result<(u32, u32), i32>` | ✅ Yes | — |
| Load CR3 (`lcr3`) | ❌ No | ✅ Yes |
| Disable/enable interrupts (`pushcli`/`popcli`) | ❌ No | ✅ Yes |
| Update TSS fields (e.g., `tss->ss0`, `tss->esp0`) | ❌ No | ✅ Yes |
| Manage process struct (`p`) | ❌ No | ✅ Yes (via `has_process`) |

---

**7. Typed Skeleton (Ready for Second Pass)**  

```rust
pub fn switchuvm(
    has_process: bool,
    kernel_stack: u32,
    page_directory: u32,
    stack_size: u32,
    kernel_base: u32,
) -> Result<(u32, u32), i32> {
    // TODO: 1. Check has_process → Err(1)
    // TODO: 2. Check kernel_stack == 0 → Err(2)
    // TODO: 3. Check page_directory == 0 → Err(3)
    // TODO: 4. Compute & return (kernel_stack.wrapping_add(...), ...)
}
```

✅ **Next Step**: Fill in the `TODO`s per the control-flow order, using only safe arithmetic and early returns. No unsafe or I/O.
