**Translation Brief #1: `copyuvm` (x86 Page Table Entry Handling)**  
*Prepared for C→Rust kernel translation (xv6-style)*

1. **Function Signature**  
   ```rust
   pub fn copyuvm(entry: u32) -> Option<(u32, u32)>
   ```
   - `entry`: x86 32-bit page table entry (PTE), raw bits as read from hardware.
   - Return: `Option<(paddr_low20, flags)>`, where:
     - `paddr_low20`: upper 20 bits of physical address (aligned to 4 KiB), i.e., `entry & !0xFFF`.
     - `flags`: lower 12 bits (protection, present, writable, user, etc.), i.e., `entry & 0xFFF`.

2. **Control-Flow Steps**
   - **Step 1**: Check present bit (`entry & 0x1`).  
     - If **clear** (`== 0`), return `None`.  
     - *Rationale*: Non-present entries indicate swapped, zero-fill, or invalid pages; no copy is possible.
   - **Step 2**: If present, compute:
     - `paddr_low20 = entry & !0xFFF_u32`  
     - `flags      = entry &  0xFFF_u32`  
     - Return `Some((paddr_low20, flags))`.

3. **Integer & Bitwidth Constraints**
   - All values are `u32`.  
   - `0x1`, `0xFFF`, `!0xFFF` are compile-time constants of type `u32`.  
   - No sign extension; bitwise ops are exact (two’s complement not relevant for `u32` masks).

4. **Ownership & Safety Rules**
   - **No heap allocations**, no mutation of input, no system calls.  
   - Pure, `const`-friendly function (but not declared `const` yet — may depend on unsafe later).  
   - Memory model: treats `entry` as *immutable data*; no pointers involved.  
   - No unsafe code *required* in this function alone — but caller must ensure `entry` reflects a valid hardware PTE (enforced externally).

5. **C Behavior Preserved**
   - Matches C logic:  
     ```c
     if (!(entry & 0x1)) return false; // or NULL in struct variant
     paddr = entry & ~0xFFF;
     flags = entry & 0xFFF;
     ```
   - **Protected page handling**: The “protected” (user/unprivileged-access denied) bit (e.g., PTE_U = 0x4) is preserved *in `flags`*, not stripped. No special case needed.

6. **Edge Cases to Check**
   - ✅ `entry = 0x0` → `None` (no present bit).  
   - ✅ `entry = 0x1` → `Some((0x0, 0x1))` (present, zero address, only present bit set).  
   - ✅ `entry = 0x87` (e.g., `PTE_P=1, PTE_W=1, PTE_U=1, PTE_PWT=0, PTE_PCD=0, PTE_A=1, PTE_D=0, PTE_PAT=0, PTE_G=0`) → `Some((0x80, 0x7))`.  
   - ✅ Any bit set beyond bits 11:0 (flags) and 31:12 (addr) is retained only in `paddr_low20`; xv6 assumes physical addresses ≤ 4 GiB (bit 32+ truncated by `u32`).

7. **Adapter Responsibilities (Caller-side)**
   - Validate that `entry` originates from a *real* page table entry (not stale or malicious).
   - Upon `Some(paddr_low20, flags)`:  
     - Allocate a physical page for the child.  
     - Copy user data from `kmap(page_table_get_vaddr(paddr_low20))` → child page.  
     - Install new entry in child page table: `new_entry = paddr_low20 | flags`.  
   - **Not this function’s job**: Allocation, mapping, copying, or installing.

8. **Generated Function Responsibilities**
   - Pure computation, branch only on present bit, mask operations.  
   - Return type strictly `Option<(u32, u32)>`.  
   - No panics, no undefined behavior.

---

### Typed Skeleton (for second pass)

```rust
pub fn copyuvm(entry: u32) -> Option<(u32, u32)> {
    // Check present bit — return None if absent
    // Compute and return (paddr, flags) if present
    // Use exact mask expressions: !0xFFF and 0xFFF (as u32)
}
```
