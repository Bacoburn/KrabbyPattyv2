**Translation Brief #1: `exec` Function (C → Rust)**  
*Target: Small xv6 x86 kernel kernel adapter layer*  

---

### 🔹 **1. Control-Flow Steps (Preserve C Semantics)**  
1. **Header type check**  
   - If `kind != ELF_PROG_LOAD (1)` → return `Ok(None)` immediately, *ignoring all other fields*.  
2. **Invalid segment validation**  
   - Check: `memory < file` → return `Err(())`  
   - Check: `address.wrapping_add(memory) < address` (i.e., u32 overflow) → return `Err(())`  
3. **Valid segment**  
   - Compute `end = address.wrapping_add(memory)`  
   - Return `Ok(Some(end))`  
   - *Note: No alignment checks or file I/O performed here* — these belong to the caller/adapter (see §4).  

> ✅ **C behavior preserved**:  
> - No early exit on invalid `kind`, `file`, `memory`—only `kind` ≠ 1 short-circuits to `Ok(None)`.  
> - Overflow checked via *wrapping* (C undefined behavior avoided via Rust’s `wrapping_add`).  
> - `memory < file` is the *only* size validity rule (C has no other checks for segment validity *before* load).  

---

### 🔹 **2. Rust Signature & Types**  
- **Function**:  
  ```rust
  pub fn exec(kind: u32, address: u32, memory: u32, file: u32) -> Result<Option<u32>, ()>
  ```
- **Types & widths**:  
  - All inputs: `u32` (32-bit unsigned integers, no assumptions about CPU word size beyond `u32`).  
  - Return `Result<Option<u32>, ()>`:  
    - `Ok(None)`: Non-loadable header (`kind ≠ 1`).  
    - `Ok(Some(u32))`: Valid loadable segment → `end` address.  
    - `Err(())`: Invalid segment (size/overflow error).  

---

### 🔹 **3. Ownership & Bounds Rules**  
- **No ownership transfer**: All arguments are primitive `u32` (copy-by-value).  
- **No allocations**: Pure computation.  
- **Bounds checks**:  
  - `memory < file`: checked directly (`if memory < file { return Err(()) }`).  
  - Overflow: checked via `address.wrapping_add(memory) < address`.  
  - *No bounds checks on `address`, `memory`, or `file` beyond these*.  
- **Invariants preserved**:  
  - `address + memory` must not overflow (u32 wraparound handled safely).  
  - Unaligned addresses are *allowed* (no alignment check in this function).  

---

### 🔹 **4. Responsibilities Split**  
| Component | Responsibility |  
|-----------|----------------|  
| **`exec` (generated function)** | - `kind` → `Ok(None)` if not `ELF_PROG_LOAD`<br>- `memory < file` or overflow → `Err(())`<br>- `end = address + memory` → `Ok(Some(end))` |  
| **Kernel adapter** (caller) | - Perform alignment check *after* `Ok(Some(end))` is returned<br>- Perform actual file read / memory copy to `[address, end)`<br>- Handle I/O errors, permissions, etc.<br>- *This function does not touch the file or memory* |  

---

### 🔹 **5. Edge Cases to Check (in adapter, *not* in `exec`)**  
- `address` unaligned (permitted here; adapter must align or error later).  
- `file == 0`, `memory > 0` → valid (bss segment), handled correctly by `memory >= file`.  
- `memory == file == 0` → valid (no-op segment), passes checks (`0 < 0` is false, no overflow).  
- `address = 0xFFFF_FFFF`, `memory = 1` → overflow (`0x1_0000_0000`) → `Err(())`.  
- `kind = 2` (e.g., `ELF_PROG_NOTE`) → `Ok(None)`.  

---

### 🔹 **6. Typed Skeleton (Body Omitted)**  
```rust
pub fn exec(kind: u32, address: u32, memory: u32, file: u32) -> Result<Option<u32>, ()> {
    // Step 1: Header type check
    // Step 2: Invalid segment checks (size/overflow)
    // Step 3: Compute and return end
}
```

> ✅ **Ready for second pass**:  
> - Implement control flow per numbered steps.  
> - Use `if`/`return` (or early `?`-free flow).  
> - No unsafe code needed.  
> - Preserve *exact* return semantics per table in §4.
