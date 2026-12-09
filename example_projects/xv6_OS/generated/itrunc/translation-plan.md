**Translation Brief for `itrunc` (xv6 x86 C → Rust)**  
*Target: Safe, deterministic, zero-undesired-IO Rust with explicit resource management.*

---

### 1. **Overall Contract & Invariants**
- **Input lifetimes**: `direct` is borrowed for the entire call; closures may be invoked during the call.
- **No mutation of `direct` slice elements** (reads only).  
- `release_direct`, `release_entry`, `release_indirect` must be called *exactly once per nonzero entry* or *once for indirect block* respectively.  
- `release_indirect` is **only** called if `has_indirect == true`.  
- `release_indirect` is a `FnOnce` — consumed after invocation (no re-use).  
- **Zero entries** in `direct` or `entries` are **skipped** (no release call).  
- After `itrunc` returns:
  - All direct addresses in `direct` **remain logically zeroed** (caller’s responsibility to clear — Rust side does *not* mutate the slice).
  - Indirect block is released and its pointer cleared — handled by `release_indirect` and its wrapper logic.
- **Thread-safety / locking**: `itrunc` assumes the caller (kernel adapter) holds the inode lock and transaction. Rust functions are *not* responsible for synchronization.

---

### 2. **Control-Flow Steps**

#### `itrunc`
1. **Iterate direct slots** (`i` from `0..NDIRECT`, i.e., `0..7` in xv6):
   - For each slot index `i`, if `direct[i] != 0` → call `release_direct(i)`.
2. **Handle indirect block** (if `has_indirect`):
   - Call `release_indirect()`.  
   - ⚠️ This closure is responsible for:
     - Reading the indirect block (via `bread`-equivalent).
     - Iterating over its 256 (`NINDIRECT`) entries.
     - Calling `release_entry(i)` for each nonzero entry at index `i`.
     - Releasing the buffer (`brelse`-equivalent).
     - Releasing the indirect block’s block itself (`bfree`-equivalent).
     - Clearing the pointer (i.e., setting the indirect slot to `0` in the inode’s address array).
3. **Postcondition**: `itrunc` returns.  
   - Caller (adapter) zeroes direct slots & inode size (per C: `ip->size = 0; iupdate(ip)`).

#### `itrunc_indirect`
- Only used by `release_indirect` implementation.  
1. Iterate over `entries` (`i` from `0..NINDIRECT`, i.e., `0..256`).
2. For each index `i`, if `entries[i] != 0` → call `release_entry(i)`.

---

### 3. **Type Signatures & Semantics**

```rust
// xv6 x86 constants (for clarity; may be in a constants module)
const NDIRECT: usize = 7;       // or 12? — adjust per actual xv6
const NINDIRECT: usize = 256;   // standard xv6
// uint = u32 (x86)

// Main function: releases direct and (optionally) indirect addresses.
pub fn itrunc(
    direct: &[u32],                             // size = NDIRECT, in-bounds verified
    has_indirect: bool,
    mut release_direct: impl FnMut(usize),      // called with *slot index* (0..NDIRECT-1)
    release_indirect: impl FnOnce(),            // called exactly once if has_indirect == true
);

// Indirection helper: processes an indirect block’s entries.
pub fn itrunc_indirect(
    entries: &[u32],                            // size = NINDIRECT
    mut release_entry: impl FnMut(usize),       // called with *slot index* (0..NINDIRECT-1)
);
```

- **Integer widths**: All addresses are `u32`. Slot indices are `usize` (Rust-native, but values ≤ 255).
- **Boundedness**: `direct.len() == NDIRECT`, `entries.len() == NINDIRECT` — caller guarantees. If not, `panic!` is acceptable (or assert in debug).
- **Ownership rules**:
  - `direct` and `entries` are *borrowed* — no mutation.
  - Closures are **consumers**: they own the release semantics (like `bfree` + `brelse` + pointer-zeroing).
  - `release_indirect: FnOnce()` enforces single-use; caller must not re-enter it.

---

### 4. **Edge Cases & Checks**
| Case | Action |
|------|--------|
| `direct[i] == 0` for all `i` | Skip `release_direct` entirely. If `has_indirect == false`, do nothing. |
| `has_indirect == true` but indirect block’s first entry is zero (or all zero) | `release_indirect()` must still be called (per C: always releases indirect block *if* `addrs[NDIRECT] != 0`); `itrunc_indirect` will call `release_entry` zero times. |
| `entries[i] == 0` | Skip in `itrunc_indirect`. |
| `itrunc_indirect` called with empty/short slice | Panic (undefined per xv6 contract). |
| Callback panics | Propagates; no cleanup inside Rust (caller handles crash). |
| Indirect block address zero (i.e., `ip->addrs[NDIRECT] == 0`) | `has_indirect == false` — no `release_indirect` call. |

---

### 5. **Responsibility Split**
| Component | Responsibility |
|-----------|----------------|
| **`itrunc` Rust function** | Visit direct slots, invoke `release_direct`, conditionally invoke `release_indirect`. No I/O. |
| **`release_direct`** | Emulates `bfree(dev, addr)` + `ip->addrs[i] = 0` (as side effect — *not* mutating `direct`). |
| **`release_indirect` (caller-supplied closure)** | Performs indirect block I/O, iterates entries via `itrunc_indirect`, releases buffer & block, zeroed pointer in inode (outside Rust). |
| **`itrunc_indirect`** | Pure iterator over entries; no I/O. |
| **`release_entry`** | Emulates `bfree(dev, addr)` for indirect-block entries. |
| **Kernel adapter (caller)** | Holds inode lock/transaction, clears direct slots & `size = 0`, persist changes. |

---

### 6. **Typed Skeleton (Body to be filled in second pass)**

```rust
pub fn itrunc(
    direct: &[u32],
    has_indirect: bool,
    mut release_direct: impl FnMut(usize),
    release_indirect: impl FnOnce(),
) {
    // TODO: iterate direct slots; call release_direct(i) for nonzero entries
    // TODO: if has_indirect, invoke release_indirect()
}

pub fn itrunc_indirect(
    entries: &[u32],
    mut release_entry: impl FnMut(usize),
) {
    // TODO: iterate entries; call release_entry(i) for nonzero entries
}
```

> ✅ Ready for second-pass implementation.
