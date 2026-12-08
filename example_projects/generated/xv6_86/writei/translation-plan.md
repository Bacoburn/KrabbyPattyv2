**Translation Brief for `writei` (C → Rust)**  
*Target: small, safe, kernel-adapter style translation*  
*Assumptions: xv6-like invariants, u32 for offsets/sizes, 512-byte block size implicit elsewhere, no direct memory access—only via callbacks.*

---

### 1. **Contract Summary (Rust Signature)**  
```rust
pub fn writei(
    size: u32,             // current inode size
    offset: u32,           // write offset (from inode start)
    count: u32,            // number of bytes to write
    block_size: u32,       // block size in bytes (e.g., 512)
    max_size: u32,         // upper bound on inode size (e.g., MAXFILE * BSIZE)
    transfer: impl FnMut(u32, u32),  // (buffer_offset, length) — caller-supplied buffer
    grow: impl FnOnce(u32),          // new_size to set on growth
) -> i32
```

- **Return** `count as i32` on success.  
- **Return** `-1` on *precondition failure* (no callbacks invoked).  
- **Return** `0` on valid `count == 0` (no callbacks invoked).

---

### 2. **Precondition Checks (Early Return, No Callbacks)**  
Execute *in order*, aborting with `-1` on first failure:

1. `if offset > size` → return `-1`.  
2. Check for **addition overflow** on `offset + count`:  
   - If `offset.checked_add(count).is_none()` → return `-1`.  
3. Let `end = offset + count`.  
   - If `end > max_size` → return `-1`.  

*Note:* `count == 0` is *not* an error—skip checks, return `0`.

---

### 3. **Transfer Execution Logic**  
If `count == 0`, return `0`.  
Otherwise, compute and invoke `transfer_inode_blocks(...)` **exactly once**, passing `offset`, `count`, `block_size`, and the user `transfer` closure.

#### Transfer behavior (per xv6 loop & example):
- The helper `transfer_inode_blocks(offset, count, block_size, transfer)`:
  - Iterates over block boundaries.
  - For each contiguous sub-range within a block, calls `transfer(buffer_offset, length)`.
  - `buffer_offset` = absolute position *within the write buffer*, 0-indexed.
  - Ranges are non-overlapping, contiguous, increasing `buffer_offset`, covering `[0, count)`.
  - Example: `offset=6`, `count=7`, `block_size=4` →  
    - Block 0 (bytes 0–3): start at buffer 0, end at block boundary (4) → write 4 bytes? No—`offset%4=2`, so first block starts at byte 2 of buffer?  
      **Correction per spec**: buffer is *unshifted*; the caller handles mapping `offset` into block offset.  
      → `transfer(0, 2)` (first partial block: bytes 0–1 of buffer map to block offset 2–3),  
         `transfer(2, 4)` (full block: bytes 2–5 of buffer map to next full block),  
         `transfer(6, 1)` (final partial block: byte 6 of buffer maps to block offset 1).

#### Implementation notes:
- **Do not inline block-division logic** — call `transfer_inode_blocks(...)` as a *provided* helper.
- Do **not** call `transfer(...)` yourself — only via the helper.

---

### 4. **Growth Handling**
Let `end = offset + count`.  
- If `end > size` (i.e., write extends the file), call `grow(end)` **exactly once**, *after* all `transfer` calls complete.  
- If `end <= size`, do **not** call `grow`.

*Note:* Since `transfer` is synchronous, growth happens post-`transfer` completion, preserving atomicity.

---

### 5. **Edge Cases to Check**
| Case | Behavior |
|------|----------|
| `count == 0` | Return `0` without any callbacks. |
| `offset == size` | Valid overwrite at EOF (no growth if `count == 0`, or growth if `count > 0`). |
| `offset + count == max_size` | Valid — `end > max_size` fails only if strictly greater. |
| `offset > 0 && offset % block_size == 0 && count % block_size == 0` | Full-block writes — still use `transfer_inode_blocks` (it will yield whole-block `transfer` calls). |
| `offset + count` overflows u32 | Early return `-1`. |

---

### 6. **Ownership & Safety Constraints**
- **All values**: `u32` (no i64, no signed offsets).  
- **Callbacks**:  
  - `transfer`: `FnMut` — may mutate state, called *multiple times*, in order.  
  - `grow`: `FnOnce` — consumed, called at most once.  
- **No unsafe code** in this function (only `impl Fn*` constraints).  
- **No borrowing of `transfer`/`grow` beyond their scope** — no stored references.

---

### 7. **Adapter Responsibilities (Caller Side)**  
The *kernel adapter* (caller of `writei`) must:
- Hold inode lock *before* calling `writei`.
- Provide `transfer_inode_blocks` in scope (extern or imported helper — *not* to be defined here).
- Handle `grow` to:  
  - Update inode size,  
  - Mark inode dirty,  
  - Log changed blocks, etc.  
- Handle `transfer` to:  
  - Map `(buffer_offset, length)` to device/page buffer and perform copy (e.g., via `memcpy` or equivalent Rust safe copy).  
- After `writei` returns, the caller continues transaction logic.

---

### Typed Skeleton (To Be Filled in Pass 2)

```rust
pub fn writei(
    size: u32,
    offset: u32,
    count: u32,
    block_size: u32,
    max_size: u32,
    mut transfer: impl FnMut(u32, u32),
    grow: impl FnOnce(u32),
) -> i32 {
    // Precondition checks
    if /* ... */ {
        return -1;
    }

    // Fast path for zero-length write
    if count == 0 {
        return 0;
    }

    let end = // ...

    // Perform transfers
    transfer_inode_blocks(offset, count, block_size, |buf_off, len| {
        transfer(buf_off, len);
    });

    // Growth logic
    if end > size {
        grow(end);
    }

    count as i32
}
```

> ✅ Ready for pass 2: fill in exact conditions, overflow checks, and `end` computation.  
> ⚠️ Do **not** import `transfer_inode_blocks` — assume it’s in scope.  
> ⚠️ Do **not** call `transfer` directly — only via `transfer_inode_blocks`.
