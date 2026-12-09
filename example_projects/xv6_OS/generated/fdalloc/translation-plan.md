**Translation Brief: `fdalloc` (C-to-Rust)**  
*Target: Small, safe, zero-allocation kernel adapter.*

---

### 1. **Control-Flow Steps (Preserve C Semantics)**  
1. Iterate slot indices `i` from `0` up to (but *excluding*) `slots`.  
2. For each `i`, call `occupied(i)` (user-provided predicate).  
3. Upon first `occupied(i) == false`:  
   - **Return `Some(i)`**.  
   - *Do not* invoke `occupied` on further indices.  
4. If loop completes without finding a free slot **or** `slots == 0`:  
   - **Return `None`**.  
5. **No side effects** in `fdalloc` itself (pure scan logic).  
   - The caller (not `fdalloc`) must perform the “write file to slot” action *after* receiving `Some(i)`.  
   - The caller is responsible for ownership transfer (e.g., `Box::into_raw` or equivalent).

---

### 2. **Rust Signature**  
```rust
pub fn fdalloc(
    slots: usize,
    occupied: impl FnMut(usize) -> bool,
) -> Option<usize>
```
- `slots`: Upper bound (noninclusive) on indices to scan.  
- `occupied`: Predicate function, called with candidate index; must be pure/strictly side-effect-free *for this scan*.  
- **Return type**: `Option<usize>` — `Some(i)` for first free slot, `None` otherwise.

---

### 3. **Integer & Safety Constraints**  
- All integer types are `usize` (platform-native, ≥16-bit, but typically 32/64-bit).  
- **No overflow risk**: Loop bound `i < slots` ensures `i ∈ [0, slots)`.  
- **Bounds check**: Loop never accesses `i ≥ slots`.  
- **No unsafe code** inside `fdalloc`; caller may use `unsafe` for file descriptor mutation.

---

### 4. **Edge Cases to Check**  
| Case | Behavior |  
|------|----------|  
| `slots == 0` | Immediately return `None`. |  
| `occupied` returns `true` for all `i ∈ [0, slots)` | Return `None`. |  
| `occupied(i)` panics | Propagate panic (no recovery; kernel panics are acceptable). |  
| `occupied(i)` returns `false` for `i ≥ slots` | **Ignored** — loop stops at `i == slots`. |  
| `occupied` mutates state | Allowed (per `FnMut`), but *semantically discouraged* for correctness; C code never mutates state in `fdalloc`. |  

---

### 5. **Responsibility Split**  
| Function | Responsibility |  
|----------|----------------|  
| **`fdalloc`** (generated) | Scans for first unoccupied slot; returns index. **No mutation**, no I/O. |  
| **Caller** (kernel adapter) | Must: <br> • After receiving `Some(fd)`, write to slot `fd` (e.g., `proc.ofile[fd] = f;`). <br> • Handle ownership of `f` (e.g., increment refcount or transfer raw ptr). <br> • Ensure `fd < slots` and `fd < NOFILE` (enforced by `slots`). |  

> ✅ **C-to-Rust equivalence**:  
> - `NOFILE` = `slots`  
> - `curproc->ofile[fd] == 0` ⇔ `!occupied(fd)`  
> - Return `-1` ⇔ `None`  
> - Return `fd` ⇔ `Some(fd)`

---

### 6. **Typed Skeleton (Body to be filled in second pass)**  
```rust
pub fn fdalloc(
    slots: usize,
    mut occupied: impl FnMut(usize) -> bool,
) -> Option<usize> {
    // TODO: Implement loop over [0, slots)
    // Return early on first !occupied(i)
    // Return None if loop completes
}
```
