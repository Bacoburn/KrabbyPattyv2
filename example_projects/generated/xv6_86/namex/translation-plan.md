### Translation Brief for `namex` (C → Rust)

1. **Purpose & Contract**  
   Replicate the control flow and semantics of `namex`, preserving:
   - Behavior of `skipelem` (component extraction, truncation ≤14 bytes, NUL-termination, trailing bytes untouched).
   - Early termination on directory mismatch, lookup failure, or explicit stop-at-parent.
   - Return `true` for successful path traversal (including stop-at-parent), `false` otherwise.
   - `next_component` and `visit` callbacks must be invoked *exactly once per component*, in path order, with precise argument semantics.
   - **Do not** parse the path manually; delegate component extraction to `next_component`.

2. **Callback Semantics**
   - `next_component(&[u8]) -> Option<(usize, [u8; 14])>`  
     Input: nonempty slice starting at a component (after leading `/`).  
     Output:  
     - `None`: no more components (end of path or only slashes remain).  
     - `Some((offset, name))` where:  
       - `offset`: index *within the input slice* of the next component start / end-of-path.  
       - `name`: 14-byte buffer holding the component, truncated per `DIRSIZ=14`, NUL-terminated *if* length < 14, and trailing bytes *unchanged* (like C `memmove` + `name[len] = 0` but no overwrite beyond `len` < 14).  
     Must match `skipelem`’s behavior *exactly*.
   - `visit([u8; 14], bool) -> bool`  
     Input:  
     - `name`: 14-byte component buffer (as returned by `next_component`).  
     - `stop_at_parent`: `true` iff `want_parent && *remaining_path_after_offset == '\0'`.  
     Must be called *once per component*, *before* advancing to next component.

3. **Control-Flow Steps**
   1. **Initialize**  
      - Let `remaining = path.as_ptr()` to the *entire NUL-terminated input slice*, *including* leading `/` (C adapter already set root).  
      - Do not inspect or modify `path` contents; treat it as read-only reference to C-allocated data.

   2. **Loop over components**  
      - Call `next_component(remaining)`  
        - `None`:  
          - If `want_parent` → return `false` (stop-at-parent but no parent exists).  
          - Else → return `true` (reached final component successfully).  
        - `Some((offset, name))`:  
          - Compute `next_remaining = &remaining[offset..]`  
          - `stop_at_parent = want_parent && (next_remaining.is_empty() || next_remaining[0] == b'\0')`  
            *(Note: C `*path == '\0'` on `path+offset`)*  
          - Call `visit(name, stop_at_parent)`  
            - If `false` → return `false`.  
            - If `true` and `stop_at_parent` → return `true` (stop early).  
          - Update `remaining = next_remaining` (i.e., advance past current component)  
          - Loop.

   3. **Edge Cases**  
      - Empty input (`path.len() == 0` or path starts with NUL):  
        - `next_component` must return `None` → behavior per step 2.  
      - Path of only slashes (e.g., `"/"` or `"///"`):  
        - `skipelem` returns `0` → `next_component` must return `None`.  
      - Path ends with trailing slash:  
        - Last component = empty string? **No**: `skipelem` skips trailing slashes, so final `path == "\0"` → no component → handled as `None`.  
      - `name` buffer:  
        - Must be exactly `[u8; 14]`.  
        - Truncation: if component length ≥ 14, copy first 14 bytes (no NUL).  
        - If length < 14: copy `len` bytes, `name[len] = 0`, others unchanged (per C `else` branch).  
        - **Rust**: ensure `name` is left as `[u8; 14]` after callback; no initialization assumed.

4. **Rust Signature & Type Rules**
   ```rust
   pub fn namex(
       path: &[u8],                        // NUL-terminated, may contain 0x00 inside (C-style)
       want_parent: bool,
       mut next_component: impl FnMut(&[u8]) -> Option<(usize, [u8; 14])>,
       mut visit: impl FnMut([u8; 14], bool) -> bool,
   ) -> bool
   ```
   - All integers: `usize` for offsets (x86-64), `bool` as-is.  
   - `path`: borrowed; `&[u8]` must be valid for lifetime of function (C-allocated, not copied).  
   - `next_component`/`visit`: mutable references via `FnMut`.  
   - No `unsafe` in Rust *body* unless delegated to callbacks (which may be `unsafe` but that’s C adapter’s burden).  
   - **No ownership transfer**: Inodes handled by C adapter (Rust side never accesses inode types).

5. **Adapter Responsibilities (C-side)**  
   - `next_component`:  
     - Implements `skipelem` logic exactly: skip leading `/`, extract up to 14 bytes, NUL-pad if short, advance past trailing `/`.  
     - Returns offset in *current slice* (not global offset).  
   - `visit`:  
     - For normal mode: performs inode lookup and traversal (via C `dirlookup`, `ilock`, etc.).  
     - For stop-at-parent mode: only verifies current inode is directory and does not descend.  
     - Returns `false` only on error (e.g., not a directory, lookup fails).  
   - `namex` (Rust): purely orchestrates callbacks; **does not** manipulate inodes, locks, or paths.

6. **Edge Case Validation**
   - Input `path` may contain internal NULs? → **No**: C `skipelem` stops at NUL, so Rust should only process until first `\0`.  
     → *Rust side*: `path` is a `&[u8]` *slice that ends at first NUL* (C adapter supplies slice up to terminator).  
   - Empty path slice (`path.len() == 0`): `next_component("")` → must return `None`.  
   - Path ending with NUL *before* first non-slash (e.g., `"/\0"`): `next_component(&[b'/', b'\0'])` → skip leading `/`, then `*path == 0` → `None`.  
   - `want_parent=true` on root: `visit(root, true)` → must succeed (root is always a directory), then return `true`.

---

### Typed Skeleton (Body Omitted)

```rust
pub fn namex(
    path: &[u8],
    want_parent: bool,
    mut next_component: impl FnMut(&[u8]) -> Option<(usize, [u8; 14])>,
    mut visit: impl FnMut([u8; 14], bool) -> bool,
) -> bool {
    // TODO: Implement control flow per brief.
    // Do not modify `path`; do not parse manually.
    // Use `next_component` and `visit` per spec.
    unimplemented!()
}
```
