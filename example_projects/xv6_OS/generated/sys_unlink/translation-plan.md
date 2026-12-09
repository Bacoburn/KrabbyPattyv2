### Translation Brief for `sys_unlink`

**Goal**: Translate the xv6 `sys_unlink` kernel syscall into a generic, safe Rust function `sys_unlink`, preserving **exactly** the control flow, error behavior, and semantic constraints of the C reference. This function is *not* a full syscall wrapper—it’s a *core logic fragment* meant to be embedded in a kernel adapter.

---

#### 1. **Top-Level Contract & Responsibilities**
- **Input**: `name: &[u8; 14]` — final path component (C `name[DIRSIZ]`, zero-padded).  
- **Output**: `Result<T, UnlinkError>` where `T` is the locked inode target.  
- **`lookup`**: Returns `None` for missing entry; `Some((target, nlink, is_directory))` for present entry.  
  - `nlink`: `i16`, must be ≥1 per C invariant; violation triggers `BadLinkCount`.  
  - `is_directory`: `bool`.  
- **`is_empty`**: Only invoked for directories. Must *not* mutate `target`.  
- **Adapter responsibilities** (outside this function):  
  - Acquire parent lock (`dp`) *before* calling `sys_unlink`.  
  - Provide `lookup` that returns locked `target` (`ip`).  
  - After `Ok(target)`, clear dir entry, decrement `nlink`s, unlock/release in original order: `dp` → `ip`.  
- **This function**: Pure logic. *No* I/O, no lock management, no allocation.

---

#### 2. **Control-Flow Steps (in order)**  
1. **Reject "." and ".."**  
   - If `name` equals `b"."` or `b".."` (exact byte match, ignoring padding), return `Err(UnlinkError::Rejected)`.  
   - *Note*: Leading dot (e.g., `.hidden`) is valid.

2. **Call `lookup`**  
   - `lookup()` must be called *exactly once*.  
   - If returns `None`, return `Err(UnlinkError::Rejected)`.  
   - If returns `Some((target, nlink, is_directory))`, proceed.

3. **Check `nlink`**  
   - If `nlink < 1`, return `Err(UnlinkError::BadLinkCount)`.  
   - *Do not* proceed to emptiness check.

4. **Directory emptiness check (if applicable)**  
   - If `is_directory`, call `is_empty(&target)`.  
   - If `is_empty(&target) == false`, return `Err(UnlinkError::Rejected)`.  
   - *Non-directory inodes skip this step entirely*.

5. **Return `Ok(target)`**  
   - Upon all checks passed, return `Ok(target)` — *authorizing* the caller to proceed with removal.

---

#### 3. **Type Signatures & Constraints**

| Symbol           | Type/Contract                                                                 |
|------------------|-------------------------------------------------------------------------------|
| `T`              | Inode target type; must be `Copy` or `Clone` (to allow `&target` borrow).    |
| `name`           | `&[u8; 14]` — *not* `&str`; may contain interior `\0`, must *not* be trimmed. |
| `UnlinkError`    | `enum UnlinkError { Rejected, BadLinkCount }` (exact variants).              |
| `lookup`         | `impl FnOnce() -> Option<(T, i16, bool)>` — *must not panic*.                |
| `is_empty`       | `impl FnOnce(&T) -> bool` — side-effect free, non-mutating.                   |
| Return `Result`  | `Result<T, UnlinkError>` — `T` returned *by value* (caller holds ownership).  |

---

#### 4. **Edge Cases to Handle Explicitly**

| Case                                      | Behavior                                  |
|-------------------------------------------|-------------------------------------------|
| `name` = `b"."` (i.e., `[46,0,...,0]`)   | → `Err(UnlinkError::Rejected)`            |
| `name` = `b".."` (i.e., `[46,46,0,...,0]`) | → `Err(UnlinkError::Rejected)`            |
| `lookup()` returns `None`                 | → `Err(UnlinkError::Rejected)`            |
| `nlink == 0` (after `lookup` success)     | → `Err(UnlinkError::BadLinkCount)`        |
| `is_directory && !is_empty(&target)`      | → `Err(UnlinkError::Rejected)`            |
| `is_directory && is_empty(&target)`       | → proceed to `Ok(target)`                 |
| `!is_directory`                           | → skip emptiness check entirely.          |

---

#### 5. **Typed Skeleton (Body Omitted)**

```rust
// Assumes `UnlinkError` is in scope as:
// enum UnlinkError {
//     Rejected,
//     BadLinkCount,
// }

pub fn sys_unlink<T: Copy + Clone>(
    name: &[u8; 14],
    lookup: impl FnOnce() -> Option<(T, i16, bool)>,
    is_empty: impl FnOnce(&T) -> bool,
) -> Result<T, UnlinkError> {
    // Step 1: Reject "." and ".."
    // Step 2: Call lookup
    // Step 3: Check nlink
    // Step 4: Check directory emptiness (if needed)
    // Step 5: Ok(target)
    unimplemented!()
}
```

---

#### 6. **Key Deviations from C to Preserve Correctness**

- **No `panic!`**: All error paths map to `Err(...)`, never `panic!`.  
- **No I/O or locking**: Function is pure logic; I/O/locking is delegated to the adapter.  
- **Zero-padding preserved**: C `name[DIRSIZ]` is *always* 14 bytes, zero-padded. Rust uses `[u8; 14]` to enforce this.  
- **`nlink` range**: `i16` is used for consistency with xv6 `struct inode.nlink`.  
- **`is_empty` called at most once**: Enforced by `impl FnOnce`.  
- **No temporary buffers**: C uses stack `de` (dirent); Rust avoids this entirely via contract.

---

**Next Step**: In the second request, implement the body of `sys_unlink` *exactly* per this brief, with explicit checks at each step and no additional assumptions.
