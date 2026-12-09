**Translation Brief #1: `write_log` (xv6 Journal Write)**  
*Prepared for controlled C→Rust kernel translation*

---

### 1. **Control-flow Steps (Exact Execution Order)**  
1. **Input validation**:  
   - `log_start` is an `i32` representing the first journal block *after* the header (i.e., `log.start` in C).  
   - `home_blocks` is a slice of `i32`s; **not owned**, only read.  
   - `copy` is a mutable callback: `FnMut(i32, i32)`.  

2. **Iteration over `home_blocks`**:  
   - For `index` from `0` to `home_blocks.len() - 1` (inclusive), in order:  
     - Compute `journal_block = log_start + 1 + index as i32`.  
       *(Note: `+1` accounts for the reserved header block at `log.start`)*  
     - **Call** `copy(home_blocks[index], journal_block)`.  

3. **No-op for empty slice**:  
   - If `home_blocks.is_empty()`, **do not invoke** `copy` even once.

---

### 2. **Rust Signature & Type Details**  
```rust
pub fn write_log(
    log_start: i32,
    home_blocks: &[i32],
    mut copy: impl FnMut(i32, i32),
)
```
- **`log_start`**: `i32` — matches `log.start` (C), valid for device block numbers.  
- **`home_blocks`**: `&[i32]` — immutable borrow; only reads active transaction blocks (header order).  
- **`copy`**: `impl FnMut(i32, i32)` — callback signature `(source_block: i32, destination_block: i32)`.  
  - Must be called **exactly once per element** in `home_blocks`.  
  - **No extra buffering or state**: purely functional semantics (side-effect: schedules I/O).  

---

### 3. **Bounds & Ownership Rules**  
- **Bounds**:  
  - `home_blocks` indices are validated by the slice iterator (no out-of-bounds).  
  - `log_start + 1 + index` must fit in `i32`; **assume caller guarantees no overflow** (C does not check).  
- **Ownership**:  
  - `home_blocks`: borrowed, **never mutated or dropped by `write_log`**.  
  - `copy`: consumes the closure; `write_log` holds it mutably during iteration.  
- **Safety**:  
  - No unsafe code in `write_log` itself.  
  - Safety of `copy`’s side effects (e.g., buffer access) is the **callee’s responsibility**.  

---

### 4. **C Behavior to Preserve**  
| C Action                          | Rust Equivalent                         | Who is responsible?         |
|-----------------------------------|-----------------------------------------|-----------------------------|
| `tail` loops `0..log.lh.n`        | `home_blocks` iterates `0..len()`      | `write_log` implementation  |
| `bread(log.dev, log.start+tail+1)`| **Not implemented here**               | *Kernel adapter (see below)*|
| `bread(log.dev, log.lh.block[tail])`| **Not implemented here**            | *Kernel adapter*            |
| `memmove`, `bwrite`, `brelse`     | **Not implemented here**               | *Kernel adapter*            |
| *Calls `copy(home, journal)`*     | **Exactly this function’s job**         | ✅ `write_log`              |

> 🔑 **Key distinction**:  
> `write_log` **only schedules the copy operation** via `copy(...)`.  
> The *actual I/O*, buffer management, and ordering guarantees (e.g., journal buffer read before home buffer) are handled by the **kernel adapter** implementing `copy`.

---

### 5. **Edge Cases to Check**  
- ✅ Empty `home_blocks`: skip `copy` entirely.  
- ✅ `log_start + 1 + index` overflow: **assumed valid by caller** (xv6 constraints).  
- ✅ `home_blocks.len() == log.lh.n` must hold per caller contract (no mismatch).  
- ❌ **Do not**:  
  - Validate `log_start`, `home_blocks`, or block numbers (C does not).  
  - Interact with hardware/devices.  
  - Mutate `home_blocks` or `log_start`.  

---

### 6. **Typed Skeleton (Body Left for Pass 2)**  
```rust
pub fn write_log(
    log_start: i32,
    home_blocks: &[i32],
    mut copy: impl FnMut(i32, i32),
) {
    // Implementation:
    // for (index, &home_block) in home_blocks.iter().enumerate() {
    //     let journal_block = log_start + 1 + index as i32;
    //     copy(home_block, journal_block);
    // }
}
```

> **Next steps for Pass 2**:  
> - Fill in the loop body.  
> - Add tests for edge cases (e.g., empty slice, single block).  
> - Verify integer arithmetic against provided examples:  
>   `log_start = 10`, `home_blocks = [40, 7, 33]` → `(40,11)`, `(7,12)`, `(33,13)`.

--- 

**Adapter Responsibilities** (not part of `write_log`):  
- The kernel adapter must implement `copy` to:  
  1. Acquire buffers (`bread`) for journal and home blocks.  
  2. Ensure journal buffer is read *before* home buffer (for recovery correctness).  
  3. Perform `memmove`, `bwrite`, and `brelse` as in the C.  
- `write_log` is **purely a scheduler** — it does not hold locks, buffers, or device state.
