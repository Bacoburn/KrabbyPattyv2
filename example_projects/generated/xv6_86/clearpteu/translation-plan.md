**Translation Brief #1: `clearpteu`**

1. **C Source Behavior (Reference)**  
   The C function `clearpteu` takes a page table entry (`entry`) of type `uint` (32-bit on x86), and returns a modified entry where the user-access bit (bit 2, value `0x004`) is cleared (set to 0), while all other bits—including the page frame address (bits 31:12), present bit (0x001), writable bit (0x002), accessed bit (0x020), dirty bit (0x040), etc.—are preserved.  
   *C semantics:* bitwise AND with `~0x004`. No side effects. No null-checking (input is assumed valid entry word). Does *not* flush TLB; caller handles that if needed.

2. **Rust Function Signature**  
   `pub fn clearpteu(entry: u32) -> u32`  
   - **Input:** `entry: u32` — raw 32-bit page table entry (physical address bits + flags).  
   - **Output:** `u32` — modified entry with user bit cleared.

3. **Bitwise Contract & Validation**  
   - Clear bit 2 (`0x004`) unconditionally.  
   - Preserve all other bits:  
     - Physical address: bits [31:12] (0xFFC00000 mask)  
     - Present (P): bit 0 (0x001)  
     - Writable (W): bit 1 (0x002)  
     - Accessed (A): bit 5 (0x020)  
     - Dirty (D): bit 6 (0x040)  
     - etc.  
   - **No runtime checks required** on `entry` value—C guarantees well-formedness.  
   - **No ownership transfer** — pure function, no heap allocation or mutation.

4. **Rust Ownership & Safety Rules**  
   - `entry` is a plain value parameter (`Copy` type).  
   - Return value is freshly computed; no aliasing or mutation.  
   - Function is `unsafe`-free — pure arithmetic, no raw pointer dereference or inline assembly.  
   - Must not panic (total, deterministic, for all `u32` inputs).

5. **Edge Cases to Check (for correctness)**  
   - Input `0x004` → must return `0x000`.  
   - Input `0x80000000 | 0x007` (high bit + present/writable/user) → must return `0x80000007 & ~0x004 = 0x80000003`.  
   - Input with user bit already clear (e.g., `0x003`) → returns same value.  
   - Input `0xFFFFFFFF` → returns `0xFFFFFFFB`.

6. **Responsibilities Split**  
   - **Rust function (`clearpteu`)**:  
     - Only computes the masked value.  
     - Must preserve all bits *except* bit 2.  
   - **Kernel adapter (C side)**:  
     - Loads the page table entry from memory (e.g., `*(uint*)addr`).  
     - Calls `clearpteu`.  
     - Stores result back to the page table.  
     - May perform TLB invalidation if needed (outside Rust function’s scope).  

7. **Typed Skeleton (Rust)**  
   ```rust
   /// Clear the user-access bit (bit 2, 0x004) in a page table entry.
   /// All other bits (flags, physical address) are preserved.
   pub fn clearpteu(entry: u32) -> u32 {
       // TODO: implement bit-clearing logic
       entry // placeholder — replace with actual implementation
   }
   ```

**Note for next pass:** Implement the body using a bitwise AND with `!0x004` (or `0xFFFFFFFb`).
