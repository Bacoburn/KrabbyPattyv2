**Translation Brief #1: `install_trans` Control-Flow & Contract Specification**

---

**1. Function Signature (pub Rust, i32-based ABI)**  
```rust
pub fn install_trans(
    log_start: i32,
    home_blocks: &[i32],
    mut copy: impl FnMut(i32, i32),
)
```
- `log_start`: journal header offset (i32), *not* the first journal block.
- `home_blocks`: immutable slice of committed destination (home) block numbers, in header commit order.
- `copy`: mutable callback with signature `FnMut(source_block: i32, dest_block: i32)`.  
  - **Source** = journal block (`log_start + 1 + index`)  
  - **Destination** = `home_blocks[index]`

---

**2. Control-Flow Steps (Exact Sequential Execution)**  
1. **Early exit for empty slice**: If `home_blocks.len() == 0`, return immediately — *no* `copy` calls.  
2. Iterate indices `index` from `0` up to `home_blocks.len() as i32 - 1`.  
   For each `index`:  
   a. Compute `journal_block = log_start + 1 + index`.  
   b. Retrieve `dest_block = home_blocks[index as usize]`.  
   c. Invoke `copy(journal_block, dest_block)`.  
3. Finish — *do not* clear commit markers or free buffers (not part of loop).

---

**3. Integer & Type Rules**  
| Item                  | Type          | Constraints                          |
|-----------------------|---------------|--------------------------------------|
| `log_start`           | `i32`         | Caller ensures `+1+index` in bounds  |
| `home_blocks`         | `&[i32]`      | Only committed block numbers; not modified |
| `journal_block`       | `i32`         | `log_start + 1 + index` (i32 wrap if overflow — *not* checked; caller contract) |
| `index`               | `usize → i32` | Cast only *after* length check; cast to `i32` for arithmetic |
| `dest_block`          | `i32`         | Loaded from slice; no validation by callee |

- **No panics on overflow**: C behavior allows wrapping; preserve exactly.  
- **No length checks beyond slice bounds**: Rust enforces `index as usize < home_blocks.len()`.

---

**4. Ownership & Borrowing**  
- `home_blocks`: `&[i32]` — read-only, no mutation, no aliasing requirement.  
- `copy`: `impl FnMut` — owned, mutable capture; may mutate internal state but *not* `home_blocks` or `log_start`.  
- **No I/O buffers**: The kernel adapter (caller) handles buffer allocation, reading, writing, releasing (`bread`/`bwrite`/`brelse`).  
- **`copy` is pure from callee’s view**: It must not depend on `home_blocks` beyond the current pair. (But may read/write buffers internally.)

---

**5. Edge Cases & Contractual Guarantees**  
| Case                          | Callee Behavior                     |
|-------------------------------|-------------------------------------|
| `home_blocks.is_empty()`      | Return immediately (0 calls)        |
| `log_start + 1 + index` overflows i32 | Unspecified (C allows wrap; callee does *not* guard) |
| `index >= home_blocks.len()`  | Rust panic (slice bounds check)     |
| Callback panics               | Unwind propagates (as in Rust)      |
| `log.lh.n == 0` (in C)        | Handled by empty slice (see above)  |

---

**6. Responsibilities Split**  
| Scope               | Callee (`install_trans`) responsibilities       | Kernel adapter responsibilities                |
|---------------------|-------------------------------------------------|-----------------------------------------------|
| Buffer I/O          | ❌ None                                         | ✅ `bread`, `brelse`, `memmove`, `bwrite`    |
| Block number validation | ❌ No checks on `home_blocks` values        | ✅ Ensure all `home_blocks[i]` are valid      |
| Commit marker clearing | ❌ Not part of loop (C does after)          | ✅ Clear *after* all `copy` calls complete   |
| Journal ordering    | ✅ Strict index-wise order                      | —                                             |

---

**7. Typed Skeleton (Body to be filled in second pass)**  
```rust
pub fn install_trans(
    log_start: i32,
    home_blocks: &[i32],
    mut copy: impl FnMut(i32, i32),
) {
    // STEP 1: Handle empty slice
    if home_blocks.is_empty() {
        return;
    }

    // STEP 2: Iterate over indices
    let n = home_blocks.len();
    // Safety: `n` ≤ i32::MAX (caller contract); but Rust slice len is usize, so cast conservatively.
    for idx in 0..n {
        let index = idx as i32;
        let journal_block = log_start + 1 + index;
        let dest_block = home_blocks[idx]; // idx < n, so safe
        copy(journal_block, dest_block);
    }
}
```

> ✅ This skeleton preserves:  
> - Exact call sequence `(log_start+1+0, home[0])`, `(log_start+1+1, home[1])`, …  
> - No early-exit on `log_start`/`home_blocks` invalid values (C behavior)  
> - Rust-only bounds safety (no UB)  
> - No external I/O (adapter-managed)  
> - Callback invoked exactly `n` times for `n > 0`.

Ready for second pass to implement `copy` behavior and handle C-side buffer semantics.
