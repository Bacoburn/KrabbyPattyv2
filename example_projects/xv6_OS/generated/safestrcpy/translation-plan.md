**Translation Brief: `safestrcpy` — C-to-Rust Kernel Function**

*Context*: A minimal kernel adapter (in Rust) wraps or replaces a C helper used for safe string copying in xv6-like environments. The helper is *not* a standard `strncpy`; it enforces strict bounded copying with guaranteed null termination, reading from a callback-provided source and writing to a callback-provided destination.

---

### 1. Control-Flow Steps (Ordered)

1. **Early exit for `count ≤ 0`**  
   - If `count <= 0`, do *nothing* — no reads, no writes, return immediately.

2. **Copy up to `count - 1` bytes**  
   - For `i` from `0` up to `count - 2` (inclusive):  
     - Read byte `b = read(i)`  
     - Write `b` via `write(i, b)`  
     - If `b == 0` (i.e., NUL), *break* the copy loop.

3. **Pad to and terminate at index `dest_len`**  
   - Let `dest_len` be the index *after* the last byte written in step 2 (i.e., `i` after loop exit, or `count - 1` if loop completed without NUL).  
   - Write a NUL byte (`0u8`) at index `dest_len` via `write(dest_len, 0u8)`.

4. **No further writes**  
   - If the loop wrote fewer than `count - 1` bytes (due to early NUL), the NUL terminator still goes at `dest_len`, and *no* bytes beyond `dest_len` are written.

5. **Edge cases**  
   - `count == 1`: Skip copying; write `0` at index `0` (i.e., `dest_len = 0`).  
   - `count == 0`: Do nothing.  
   - Source contains NUL before `count - 1` bytes: copy only up to and *including* the NUL; then write terminator *after* that (so two NULs if NUL was copied at position `k < count - 1`).  
     ✅ *Example*: `count = 6`, source = `['a', 0, ...]` → writes at indices `0: 'a'`, `1: 0` (copied), `2: 0` (terminator). Result: `[b'a', 0, 0]` at positions `0,1,2`.

---

### 2. Exact Signature & Type Constraints

```rust
pub fn safestrcpy(
    count: i32,
    mut read: impl FnMut(usize) -> u8,
    mut write: impl FnMut(usize, u8),
)
```

- **`count`**: Signed 32-bit integer (`i32`).  
  - *Negative or zero*: no operation.
- **`read(usize) -> u8`**:  
  - Must be *idempotent* for repeated calls at same index (though only called once per index in practice).  
  - *No guarantee* about boundsafety — caller must ensure `read(i)` for `i < count - 1` is valid.
- **`write(usize, u8)`**:  
  - Must accept indices only up to `count - 1` (since `count - 1` ≤ max index written; actual max is `dest_len`, and `dest_len ≤ count - 1`).  
  - Writes are *exclusive* (no overlapping/duplicate writes beyond spec).

---

### 3. Bounds & Ownership Rules

| Rule | Specification |
|------|---------------|
| **Index range** | `read` only called for `i ∈ [0, count-2]` when `count ≥ 2`. |
|                  | `write` called for `i ∈ [0, dest_len]`, where `dest_len ≤ count - 1`. |
| **Overflow** | `count` up to `2^31 - 1`. But `count - 1` for `count = i32::MIN` is undefined — in practice kernel uses small counts. *Adapter must clamp/validate* if `count > INT_MAX` not possible (already `i32`). |
| **Zero termination** | Guaranteed exactly once at `dest_len`. |
| **Memory safety** | *No raw pointers*. All access via callbacks. Rust enforces no out-of-bounds writes. |
| **No mutation of callbacks** | Callbacks are `mut` only to allow internal state (e.g., buffer cursors), but *not* to capture foreign mutability beyond their scope. |

---

### 4. C Behavior Preserved

| C behavior | Rust contract |
|------------|---------------|
| Returns original destination pointer | *Omitted* — no pointer semantics. Adapter must manage destination address tracking *externally*. |
| Copies at most `count - 1` bytes, including NUL | ✅ Implemented via loop up to `count-2`, breaking on NUL. |
| Always appends NUL (even if truncation) | ✅ Writes `0` at `dest_len`. |
| No writes after NUL terminator (beyond spec) | ✅ Stops writing after one terminator. |
| `count ≤ 0` → no-op | ✅ |

> 🔔 **Note**: The C version returns the destination pointer (e.g., `char *safestrcpy(char *dest, const char *src, int count)`).  
> In Rust, *no return* is expected — the caller manages destination addressing *via the `write` callback*. The adapter is responsible for providing a `write` implementation that tracks and validates destination offsets.

---

### 5. Responsibility Split

| Responsibility | Adapter (Rust caller) | Generated `safestrcpy` function |
|----------------|------------------------|----------------------------------|
| Allocate / manage destination buffer | ✅ | ❌ |
| Provide `write(offset, byte)` that checks bounds & writes into buffer | ✅ | ❌ (assumes safe) |
| Provide `read(offset)` that reads from source | ✅ | ❌ (assumes safe) |
| Pass correct `count` (clamped, valid) | ✅ | ❌ (but `safestrcpy` must *not* assume `count` fits in `usize`) |
| Ensure `read`/`write` callbacks handle out-of-bounds (if `count` too large) | ✅ | ❌ |
| Implement logic (steps 1–4 above) | ❌ | ✅ |

---

### 6. Typed Skeleton (Body for Second Pass)

```rust
pub fn safestrcpy(
    count: i32,
    mut read: impl FnMut(usize) -> u8,
    mut write: impl FnMut(usize, u8),
) {
    // TODO: Implement per control-flow steps above
    // - Early return for count <= 0
    // - Loop for i in 0..(count - 1) max, read, write, break on NUL
    // - Write terminator at final dest_len
}
```

> ✅ **Do not fill in body** — this skeleton is for the *next* request to implement.

Let me know when you're ready for the implementation.
