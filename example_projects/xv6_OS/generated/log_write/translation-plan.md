**Translation Brief #7: `log_write` — C-to-Rust Kernel Function**

---

### **1. Control-Flow Steps (Preserved from C)**

| Step | C Behavior | Rust Semantics |
|------|------------|----------------|
| 1 | *Caller* ensures `log.lh.n < LOGSIZE` and `log.lh.n < log.size - 1`, else panics. | **Adapter responsibility**: Pre-check `blocks.len() <= LOGSIZE` and `blocks.len() <= LOGSIZE - 1`. If violated, return `(blocks.len(), -1)` *or* panic inside adapter *if* panic behavior is required (see §4). |
| 2 | *Caller* ensures `log.outstanding >= 1`, else panics. | **Adapter responsibility**: Enforce `outstanding >= 1` before calling `log_write`. If violated, handle accordingly (e.g., panic or error return — *specify in adapter contract*). |
| 3 | Loop `for (i = 0; i < log.lh.n; i++)` to find first `log.lh.block[i] == b->blockno`. | Loop over `blocks` up to `blocks.len()` (exclusive). Return first index `i` where `blocks[i] == block`. |
| 4 | If no match found (`i == log.lh.n`), increment `log.lh.n`. | If not found (`i == blocks.len()`), increment logical length (`blocks.len()` → new length). **Note**: `blocks` is immutable; caller must hold mutable reference or clone for mutation — *see ownership rules*. |
| 5 | Store `b->blockno` into `log.lh.block[i]`. | Store `block` into the `blocks` slice at index `i`. Since `blocks` is `&[i32]`, this requires a mutable buffer *outside* this function — *see §2*. |
| 6 | Set `b->flags |= B_DIRTY` (`0x4`). | Compute `flags | 0x4` and return as second result. Preserve all other bits. |
| 7 | Acquire/release of `log.lock` handled outside (by caller/adapter). | **Adapter responsibility**: Locking is *not* done in `log_write`; assume thread-safety via surrounding synchronization. |

---

### **2. Function Signature & Data Rules**

- **Function name**: `log_write`
- **Signature** (final):
  ```rust
  pub fn log_write(blocks: &mut [i32], block: i32, flags: i32) -> (usize, i32)
  ```
  > ✅ **Changes from draft prompt**: `blocks` must be `&mut [i32]` to allow mutation of entry at index `i`. The prompt’s `&[i32]` is *insufficient* because the C version writes to `log.lh.block[i]`. Clarified below.

#### **Types & Bounds**
| Field | C | Rust | Constraint |
|-------|---|------|------------|
| `block` | `int` (32-bit) | `i32` | Exact 32-bit signed comparison. |
| `blocks[i]` | `int block[LOGSIZE]` | `i32` in slice | Only indices `[0, blocks.len())` are valid; must not exceed capacity. |
| `blocks.len()` | `log.lh.n` | `usize` | Logical count (≤ capacity). |
| `i` | `int` (loop index) | `usize` (from `0..blocks.len()`) | Search index, range `[0, blocks.len()]`. |

#### **Ownership & Mutation**
- `blocks` is **mutable slice** (`&mut [i32]`) because C modifies `log.lh.block[i]`.
- Function *only* modifies the slice **at index `i`**, *if* `i < blocks.len()` (i.e., update in-place).
- If `i == blocks.len()`, caller must *extend* the slice (e.g., via `push`) *before* this call — *or* this function takes capacity-aware slice (e.g., `&mut [i32]` with known capacity ≥ `LOGSIZE`).  
  → **Adapter design choice**: either:
  - **Option A**: `blocks` is pre-extended to length `n+1` (caller does), so `blocks[i] = block` is safe, or  
  - **Option B**: Return `(i, flags)` and let adapter handle insertion into underlying array.

> ⚠️ **Clarification**: The C function *does* mutate the journal entry. Thus, **Rust must accept `&mut`**. The prompt’s `&[i32]` is incompatible with C semantics.

#### **Return Value**
- `(usize, i32)` where:
  - `usize`: index `i` where `block` was found (or appended if `i == original_len`).
  - `i32`: `flags | 0x4` (preserves all bits of `flags`, sets `B_DIRTY = 0x4`).

---

### **3. Edge Cases & Checks (to Implement or Delegate)**

| Case | Behavior | Who handles? |
|------|----------|--------------|
| `blocks.len() > LOGSIZE` or `blocks.len() > LOGSIZE - 1` | Panic in C | **Adapter**: pre-check and panic *before* calling `log_write`. |
| `log.outstanding < 1` (i.e., not in transaction) | Panic in C | **Adapter**: pre-check and panic or error-return. |
| Empty slice `[]` | `i = 0`, `blocks.len()` (0) becomes new count → returns `(0, flags \| 0x4)` | Handled: loop not entered, `i = 0`, `i == blocks.len()` (true), so set `blocks[0] = block`. Requires capacity ≥1. |
| Duplicate at index 0 of `[40, 7, 40]` | Finds `i = 0`, does **not** increment `log.lh.n` (stays 3) | Handled: `i < blocks.len()` ⇒ no increment, just update `blocks[0]`. |
| Duplicate at index `n-1` | Finds at end, updates, no length change | Handled. |
| Block not present, `blocks.len() < capacity` | Append: `blocks[i] = block`, then caller extends logical length. | Function sets `blocks[i] = block` where `i = blocks.len()`, but must be in-bounds. Adapter must ensure capacity. |

> ✅ **Critical**: Index `i` may be `blocks.len()`, and `blocks[i] = block` must be safe ⇒ `blocks` must have `len() + 1 ≤ capacity`. So:  
> **Precondition**: `blocks.capacity() ≥ blocks.len() + 1`.  
> **Adapter must enforce** or caller guarantees.

---

### **4. Responsibility Split**

| Responsibility | Adapter (caller) | Generated `log_write` function |
|----------------|------------------|-------------------------------|
| Check `log.lh.n >= LOGSIZE` → panic | ✔️ | — |
| Check `log.outstanding < 1` → panic | ✔️ | — |
| Acquire/release `log.lock` | ✔️ | — |
| Ensure capacity ≥ `blocks.len() + 1` | ✔️ | — |
| Update logical `log.lh.n` if appending | ✔️ (after `log_write` returns) | — |
| Search & find index `i` | ✔️ | `for` loop over `blocks[..blocks.len()]` |
| Write `block` into `blocks[i]` | — | `blocks[i] = block` |
| Compute `flags \| 0x4` | — | Return `flags \| 0x4` |
| Return `(i, flags \| 0x4)` | — | Return tuple |

---

### **5. Typed Skeleton**

```rust
// Precondition (enforced by adapter):
// - blocks.capacity() >= blocks.len() + 1
// - blocks.len() <= LOGSIZE
// - blocks.len() <= LOGSIZE - 1
// - log.outstanding >= 1 (adapter check)

pub fn log_write(blocks: &mut [i32], block: i32, flags: i32) -> (usize, i32) {
    // 1. Search for block in blocks[0..blocks.len())
    let mut i: usize = 0;
    let len = blocks.len(); // logical length
    while i < len {
        if blocks[i] == block {
            break;
        }
        i += 1;
    }

    // 2. Write block at slot i (i ∈ [0, len], safe due to capacity)
    blocks[i] = block;

    // 3. Compute new flags
    let new_flags = flags | 0x4; // B_DIRTY

    // 4. Return (index, flags)
    (i, new_flags)
}
```

> 🔁 **Next step**: The adapter will handle extending `blocks.len()` by 1 *if* `i == len`, and update `log.lh.n` accordingly.

Let me know when you're ready to generate the full implementation (with bounds checks or panic on precondition violations), or adjust the signature to use `Vec`/capacity-aware APIs.
