**Translation Brief: `bmap` and `bmap_slot` — C-to-Rust Kernel Function Mapping**

---

**1. Core Intent & Contract (Preserve xv6 semantics)**  
- `bmap` must implement *exactly* the control flow of the C `bmap`, including short-circuiting on the direct check *before* subtracting `NDIRECT`.  
- `bmap_slot` is a *pure* slot-allocation helper: non-zero `current` → return `current`; zero `current` → call `allocate()` once and return the result.  
- **No panics in Rust**: `None` in `bmap` corresponds to the C `panic("bmap: out of range")`. The *caller* (Rust adapter) must decide how to handle `None` (e.g., panic, return error).  
- `bmap` is *stateless* in Rust: no inode, buffers, or locking. It delegates side effects (allocation, disk reads/writes, logging) to callbacks. xv6’s `bmap` mutates `ip->addrs` and manages `bp`/`log`; Rust does not.

---

**2. Control-Flow Step-by-Step for `bmap`**

| Step | C Code Equivalent | Rust Action |
|------|-------------------|-------------|
| 1 | `if(bn < NDIRECT)` | Check `logical < direct_count`. If **true**, invoke `direct(logical)` **once**, wrap in `Some`, return. |
| 2 | `bn -= NDIRECT;` | Compute `index = logical - direct_count` *only if step 1 fails*. **Do not compute until after direct check.** |
| 3 | `if(bn < NINDIRECT)` | Check `index < indirect_count`. If **true**, invoke `indirect(index)` **once**, wrap in `Some`, return. |
| 4 | `panic(...)` | Otherwise, return `None`. |

**Critical Bounds**:  
- `direct_count`, `indirect_count` are `u32` (xv6 uses `uint`, 32-bit on x86).  
- `logical` is `u32` (block number).  
- `index = logical - direct_count` is safe *only* when `logical >= direct_count`, ensured by step 1. No underflow possible.  
- **No overflow checks needed**: Rust `u32::checked_sub` unnecessary — branch guards ensure `logical >= direct_count` before subtraction.

---

**3. Ownership, Bounds & Safety Rules**

| Aspect | Rule |
|--------|------|
| **Integer widths** | All arithmetic uses `u32` (matches `uint` on xv6 x86). |
| **Callback calling** | `direct(...)` and `indirect(...)` called **exactly once**, *only* in their respective branches. Rust enforces via `impl FnOnce`. |
| **Side effects** | Callbacks are the *only* place to perform I/O. Rust guarantees no hidden mutation. |
| **Null/zero handling** | C uses `addr == 0` to decide allocation. In Rust, this is *caller’s concern*: the callback (`direct`/`indirect`) receives the block index and decides allocation logic. |
| **Locking** | Not in scope. Assume caller (Rust adapter) holds inode lock. |
| **Lifetime** | `bmap` is pure — no borrow checker issues. Callbacks are `FnOnce` so can capture owned resources. |

---

**4. `bmap_slot` Specification**

| Input | Behavior |
|-------|----------|
| `current != 0` | Return `current` unchanged. `allocate()` **must not be called**. |
| `current == 0` | Call `allocate()` **exactly once**, return result. |
| **No side effects in Rust**: `allocate()` must be the caller’s hook for `balloc()` or equivalent. |

**Type**: `bmap_slot` returns `u32` (block address, 0 = unallocated).

---

**5. Responsibilities Separation**

| Component | Responsibilities |
|-----------|------------------|
| **`bmap` function** | Pure logic: range check, index arithmetic, callback invocation. Returns `Option<T>`. |
| **`bmap_slot` function** | Pure slot resolution: zero-check + allocate-or-return. Returns `u32`. |
| **Kernel adapter (caller)** | Holds inode lock, manages buffers (`bread`/`brelse`), writes indirect blocks (`log_write`), allocates disk blocks (via `balloc`), handles `panic` for `None` via `bmap`. |

---

**6. Typed Skeleton (to be filled in second pass)**

```rust
// bmap: Rust equivalent of xv6 bmap — pure logic, no I/O
pub fn bmap<T>(
    logical: u32,
    direct_count: u32,
    indirect_count: u32,
    direct: impl FnOnce(u32) -> T,
    indirect: impl FnOnce(u32) -> T,
) -> Option<T> {
    // Step 1: Direct range
    if logical < direct_count {
        return Some(direct(logical));
    }

    // Step 2: Compute index (safe due to above check)
    let index = logical - direct_count;

    // Step 3: Indirect range
    if index < indirect_count {
        return Some(indirect(index));
    }

    // Step 4: Out of range
    None
}

// bmap_slot: slot resolution helper
pub fn bmap_slot(current: u32, allocate: impl FnOnce() -> u32) -> u32 {
    if current != 0 {
        current
    } else {
        allocate()
    }
}
```

**Notes for Implementation**:  
- `bmap` never panics — `None` is the canonical "out-of-range" signal.  
- `bmap_slot` does not validate `allocate()`’s result (e.g., 0 is acceptable if caller permits unallocated slots).  
- Ensure `indirect_count` is ≤ `u32::MAX - direct_count` (xv6 constraints guarantee `NDIRECT + NINDIRECT < 1<<20`, safe).  
- `FnOnce` enforces one-time callback use; no accidental reuse.

Ready for second-pass filling of body with full safety annotations, test cases, and integration into the adapter layer.
