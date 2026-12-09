**Translation Brief #1: `read_head` (C-to-Rust Kernel Decoding Function)**

1. **Function Purpose & Contract**  
   - Decodes the first 124 bytes of a log header (little-endian i32 metadata) into a mutable output array.  
   - **Only performs byte-to-integer decoding and range validation**.  
   - **No I/O, no buffer management, no state mutation beyond `blocks`**.  
   - Preserves C semantics:  
     - `n` (at offset 0) is a signed i32, interpreted as count.  
     - `block[i]` values (offsets 4 + 4*i) are signed i32, little-endian.  
     - Invalid `n` (negative or > 30) → return `None`, leave `blocks` *unchanged*.  
     - Valid `n` → write exactly `n` decoded values into `blocks[0..n]`, return `Some(n as usize)`.

2. **Rust Signature**  
   ```rust
   pub fn read_head(header: &[u8; 124], blocks: &mut [i32; 30]) -> Option<usize>
   ```

3. **Bounds & Safety Rules**  
   - `header`: fixed 124 bytes → indices `[0..124]` are always in-bounds.  
   - `blocks`: fixed 30 elements → indices `[0..30]` safe for writes *only if count ≤ 30*.  
   - Use checked arithmetic:  
     - `n` must be `>= 0` and `<= 30`.  
     - Loop index `i` must satisfy `i < n` and `i < 30` (but `n <= 30` ensures `i < 30`).  
   - **No unsafe code** — rely on `slice::get`, `u32::from_le_bytes`, `i32::from_le_bytes`, and range checks.

4. **Data Extraction Rules**  
   - **Count (i32 at bytes 0..4)**:  
     ```rust
     let n_raw = i32::from_le_bytes([header[0], header[1], header[2], header[3]]);
     if n_raw < 0 || n_raw > 30 { return None; }
     let n = n_raw as usize;
     ```  
   - **Block entries**: For `i in 0..n`, read i32 at `4 + 4*i .. 8 + 4*i`.  
     - Verify `4 + 4*i + 3 < 124` (but `n ≤ 30` ensures `4 + 4*29 + 3 = 123`, so safe).  
     - Use `i32::from_le_bytes` on the 4-byte slice.

5. **C Behavior Preserved**  
   - If `lh->n < 0` or `lh->n > log.lh.capacity` (here, `30`), no writes to `log.lh.block[]`.  
   - If `lh->n == 0`, no writes — `blocks` untouched.  
   - `blocks[0..n]` overwritten, `blocks[n..]` unchanged.  
   - Input bytes are *never* mutated (read-only `&[u8; 124]`).  
   - Return type `Option<usize>` encodes success (some count) vs. invalid count (none).

6. **Edge Cases to Check**  
   - `n_raw == 0` → return `Some(0)` (empty loop, no writes).  
   - `n_raw == -1` → return `None`.  
   - `n_raw == 30` → valid (write all 30 slots).  
   - `n_raw == 31` → return `None`.  
   - Header bytes may be arbitrary (e.g., all zeros) — rely on bounds, not content sanity.

7. **Ownership & Responsibility Split**  
   - **Caller responsibilities (adapter)**:  
     - Provides correct-sized buffers (`header: [u8; 124]`, `blocks: [i32; 30]`).  
     - Ensures `header` contains valid serialized header data (as produced by xv6’s `logheader` layout).  
     - Handles I/O, disk locking, and buffer release.  
   - **Generated function responsibilities**:  
     - Decode bytes *exactly*.  
     - Enforce `n` bounds (0–30 inclusive).  
     - Return `Option<usize>` without side effects beyond `blocks`.  
     - No interaction with global state.

---

### Typed Skeleton (Body Omitted)

```rust
pub fn read_head(header: &[u8; 124], blocks: &mut [i32; 30]) -> Option<usize> {
    // 1. Decode count from bytes 0..4 (i32 little-endian)
    // 2. Check: negative or > 30? → return None
    // 3. For i in 0..count:
    //    - Compute byte offset = 4 + 4*i
    //    - Read bytes [offset..offset+4] as i32 LE
    //    - Store into blocks[i]
    // 4. Return Some(count as usize)
}
```
