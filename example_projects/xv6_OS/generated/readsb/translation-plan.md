**Translation Brief: `readsb` from xv6 C to Rust**

1. **Function Signature & Contract**  
   - `pub fn readsb(block: &[u8; 28]) -> [u32; 7]`  
     - **Input**: A borrowed fixed-size array of exactly 28 bytes, representing the raw disk block data.  
     - **Output**: A fixed-size array of 7 `u32` values, decoded in **little-endian** order from byte offsets `0, 4, ..., 24`.  
     - **No panics**: Must be `const fn`-compatible where possible (though not required here), and handle all 28-byte inputs robustly.  
     - **Lifetime**: Input is borrowed only; no mutation, allocation, or side effects.

2. **Byte Layout & Encoding Behavior to Preserve**  
   - Bytes at offsets `0–3` → first `u32` (little-endian: byte 0 = LSB).  
   - Bytes at offsets `4–7` → second `u32`, etc.  
   - All 28 bytes must be read *in order*; no skipping or reordering.  
   - High 8 bits of each 32-bit word (i.e., bytes at offsets `3,7,11,...`) are preserved—including signless zeros (e.g., `0x00`, `0xFF` treated as raw bits).  
   - Behavior matches: `((u32)(block[3*i] | (block[3*i+1]<<8) | (block[3*i+2]<<16) | (block[3*i+3]<<24)) for i in 0..7)`  
     (Note: offsets are `4*i`, not `3*i`; corrected below.)

3. **Correct Offsets & Loop Indices**  
   - For word `i ∈ [0,6]`, read bytes at `4*i`, `4*i+1`, `4*i+2`, `4*i+3`.  
   - *Not* `3*i` — *xv6 uses 32-bit words, so stride is 4 bytes*.  
   - Safe indexing: max accessed byte = `4*6 + 3 = 27` → within `[0,27]` of 28-byte slice.

4. **Rust Ownership & Safety Rules**  
   - Input is `&[u8; 28]` → statically guaranteed to have length 28.  
   - No `unsafe` required: use `u32::from_le_bytes([u8; 4])` (available since Rust 1.32).  
   - Return array must be constructed element-by-element (or via array comprehensions via `std::array::from_fn` in stable).  
   - No panics on valid input; if ever used with non-28-byte inputs, caller error.

5. **Edge Cases to Validate (by caller, not function)**  
   - Caller must ensure:  
     - `block` has exactly 28 bytes.  
     - `block` originates from a locked superblock buffer (kernel responsibility—*not* handled by `readsb`).  
     - Buffer is released *after* `readsb` returns (adapter’s responsibility).  
   - Function itself may assume `block.len() == 28` (enforced by type).

6. **Kernel Adapter Responsibilities (outside `readsb`)**  
   - Acquire & lock disk block 1 (via `bread(1)`).  
   - Extract first 28 bytes (e.g., `b->data` truncated/copy to `[u8;28]`).  
   - Release buffer (via `brelse`) *after* copying into the array for `readsb`.  
   - Ensure no concurrent access during decoding.  

7. **Rust Skeleton (Typed, Body Blank)**  
```rust
pub fn readsb(block: &[u8; 28]) -> [u32; 7] {
    // TODO: Decode 7 little-endian u32s at offsets 0,4,...,24
    // Use `std::array::from_fn` or manual indexing + `u32::from_le_bytes`
    // Example (partial skeleton):
    /*
    [
        u32::from_le_bytes([block[0], block[1], block[2], block[3]]),
        u32::from_le_bytes([block[4], block[5], block[6], block[7]]),
        // ...
        u32::from_le_bytes([block[24], block[25], block[26], block[27]]),
    ]
    */
    unimplemented!()
}
```

> **Note for second pass**: The body will be filled in with a 7-element array literal using `u32::from_le_bytes` and explicit byte indices. No loops or `unsafe`—prioritize clarity and correctness.
