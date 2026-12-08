**Translation Brief for `deallocuvm`**

1. **Function Signature & Linkage**  
   - `pub extern "C" fn deallocuvm(address: u32, has_table: bool) -> u32`  
     *(Note: Use `extern "C"` to match C ABI; C callers expect no name mangling.)*  
   - No panics allowed — must be `no_std`-compatible and exception-safe.  
   - Inputs validated at C level: `address` assumed page-aligned (i.e., `address & 0xFFF == 0`).  
     **Rust responsibility**: *Do not assert alignment* (C contract), but use safe bit ops.

2. **Integer Types & Widths**  
   - `address: u32`, `has_table: bool` (C: `int`, but only 0/1 used)  
   - Constants:
     - `4096 = 0x1000_u32` (4 KiB page size)
     - `0x003f_ffff_u32 = !(0x003f_ffff)` masks low 26 bits (i.e., clears top 6 bits)
     - `0x0040_0000 = 4 MiB`

3. **Control-Flow Steps**  
   1. **Branch on `has_table`**  
      - `if has_table` → return `address.wrapping_add(4096)`  
      - `else` → return `(address & !0x003f_ffff_u32).wrapping_add(0x0040_0000)`  
   2. **Bitmask logic**  
      - `!0x003f_ffff_u32` = `0xffc0_0000_u32` (clears bits [25:0], keeps [31:26])  
      - So `(address & 0xffc0_0000).wrapping_add(0x0040_0000)` = round down to 4 MiB boundary, then jump to next 4 MiB.

4. **C Behavior to Preserve**  
   - Exact numeric equivalence:  
     - `has_table ? address + 4096 : ((address & ~0x3FFFFF) + 0x400000)`  
   - **No subtraction or loop compensation**: the result is *the next address to process*; C’s `for` loop will use it as `address = next`.  
   - No side effects: pure function (no memory I/O, no state mutation).  
   - Edge case: `address` at `0xffc0_0000` + `0x0040_0000` wraps to `0` (use `wrapping_add` to avoid panic).

5. **Edge Cases & Safety**  
   - `address = 0xffc0_ffff_u32` (last 4 KiB before 4 MiB boundary) + `has_table = false`:  
     - `(0xffc0_ffff & 0xffc0_0000) = 0xffc0_0000`  
     - `0xffc0_0000.wrapping_add(0x0040_0000) = 0x0000_0000` (wrap to 0, as expected).  
   - `has_table = true`, `address = 0xffff_f000`:  
     - `0xffff_f000.wrapping_add(0x1000) = 0x0000_0000` (wrap allowed per spec).  
   - **No overflow checks needed** — use `.wrapping_add` explicitly.

6. **Ownership & Borrowing**  
   - Pure value types: no borrowing, no heap allocations, no `Drop` — pure arithmetic.  
   - No unsafe code required (all operations are safe on `u32`).

7. **Responsibilities Split**  
   - **Generated Rust function**:  
     - *Only* compute and return the next address per the above rules.  
   - **Kernel adapter (C caller)**:  
     - Iterates over page tables, checks presence of PTEs, frees actual pages, and manages global state (e.g., `kmem.freelist`, `pgdir`).  
     - Uses the return value as the loop increment target.

---

**Typed Skeleton (to be filled in second pass)**

```rust
#[no_mangle]
pub extern "C" fn deallocuvm(address: u32, has_table: bool) -> u32 {
    // TODO: Implement control flow and bitmask logic per brief
    // DO NOT add extra side effects, assertions, or borrow anything.
}
```
