**Translation Brief: `userinit` Function (xv6-style)**  
*Prepared for C-to-Rust kernel translation.*

---

### 1. **Control-Flow Steps (C to Rust Semantics)**  
1. **Input validation (non-fatal, but checked)**  
   - Ensure `user_code`, `user_data`, `privilege` are within valid range:  
     - `user_code` and `user_data` must be ≤ 3 (since segment selectors are 16-bit, first 3 bits = index, last 2 bits = RPL; only 4 possible GDT entries used).  
     - `privilege` must be 0 (kernel) or 3 (user); typically 3 for `userinit`.  
     - `page_size` is a power-of-two (×1) — used directly as `esp`; no masking needed, but assert `page_size ≥ 4` (min stack alignment for x86).  
     - `interrupts` is a raw `eflags`-like value (e.g., `0x200` = IF=1). No reinterpretation.  

2. **Construct segment selectors (`cs`, `ds`)**  
   - `cs = (user_code as u16) << 3 | (privilege & 0x3)`  
   - `ds = (user_data as u16) << 3 | (privilege & 0x3)`  
   *(Per xv6: `ds` reused for `es` and `ss`; no `fs`, `gs` set here.)*  

3. **Assign outputs per contract**  
   - `cs` → returned as first `u16`  
   - `ds` → returned as second `u16`  
   - `eflags = interrupts` (bit-for-bit copy)  
   - `esp = page_size` (used as initial stack pointer)  
   - `eip = 0` (user code entry point is *set elsewhere*; this is just the trap-frame init)  

4. **Edge case handling**  
   - `privilege` masked with `0x3` to suppress high bits — C assumes input may be untrusted.  
   - `page_size` is *not* modified (C uses `pgsize` directly).  
   - **No allocation or state mutation in Rust function** — pure translation of parameters to tuple.  
   - In xv6 C, `userinit` *also* sets up a page table and process state — but this Rust *function* is *only* the frame-builder stub (see §4).  

---

### 2. **Rust Signature & Safety Rules**  
- **Signature:**  
  ```rust
  pub fn userinit(
      page_size: u32,
      user_code: u16,
      user_data: u16,
      privilege: u16,
      interrupts: u32,
  ) -> (u16, u16, u32, u32, u32)
  ```
- **Integer widths & ranges (strict):**  
  - All inputs are `u16`/`u32` as per contract.  
  - Outputs: `(cs: u16, ds: u16, eflags: u32, esp: u32, eip: u32)`  
- **Ownership/bounds rules:**  
  - **No heap allocation**, **no mutation**, **no `unsafe` required** (all operations are safe bit twiddling).  
  - Segment index validation: `user_code ≤ 7`, `user_data ≤ 7` (x86 3-bit index), but `privilege` mask `& 0x3` ensures correct RPL.  
  - No panics expected — but optional `debug_assert!` for `privilege & !0x3 == 0` or `page_size >= 4`.  
- **C behavior to preserve:**  
  - `cs = (user_code << 3) | privilege`, etc.  
  - `esp = page_size`, `eip = 0`, `eflags = interrupts`.  
  - `ds` reused for `es`, `ss` — but those aren’t *returned* here (they’re loaded later by kernel adapter).  

---

### 3. **Boundary & Edge Cases to Check**  
| Case | Behavior | Rust Implementation |
|------|----------|---------------------|
| `privilege = 0b1111_1111` (e.g., 0xFF) | Masked to `0x3` (only lower 2 bits used for RPL) | `privilege & 0x3` |
| `user_code = 8` (invalid index) | C won’t fail, but GDT load may fault later | No check in Rust (design decision: caller validates) |
| `page_size = 0` or `1–3` | `esp` set to `0` → stack overflow on use | `debug_assert!(page_size >= 4)` (optional, for safety) |
| `interrupts = 0x2` (reserved bit set) | Passed as-is; `eflags` loading may fault | Pass `interrupts` unchanged |

---

### 4. **Separation of Responsibilities**  
| Component | Responsibility |
|-----------|----------------|
| **`userinit` (generated Rust function)** | Pure, deterministic transformation: inputs → `(cs, ds, eflags, esp, eip)` |
| **Kernel adapter** (Rust driver code, e.g., `context.rs`, `process.rs`) | - Allocates/maintains trap frame or process struct <br> - Calls `userinit` to *populate* `cs`, `ds`, `eip`, etc. <br> - Performs actual GDT loading, `mov ds, ax`, `lidt`, etc. <br> - Manages page tables, process state, scheduling |

---

### 5. **Typed Skeleton (Body to Implement in Pass 2)**  
```rust
/// Build initial user-mode trap frame state.
/// Returns (cs, ds, eflags, esp, eip).
pub fn userinit(
    page_size: u32,
    user_code: u16,
    user_data: u16,
    privilege: u16,
    interrupts: u32,
) -> (u16, u16, u32, u32, u32) {
    // TODO: Validate inputs (e.g., debug_assert) if desired
    // TODO: Compute segment selectors and return tuple per spec

    // Placeholder (to be filled):
    (0, 0, 0, 0, 0)
}
```  

✅ Ready for second-pass implementation.
