**Translation Brief #1: `sys_mkdir` (xv6 x86 → Rust)**  
*Control-flow steps, contracts, and skeletal structure for safe translation*

---

### 1. **High-level contract (preserve C semantics exactly)**  
- **Entry point**: `pub fn sys_mkdir(path: impl FnOnce() -> bool) -> Option<(i16, i16, i16)>`
- **Input validation**:  
  - `path()` is called *once* to validate the user-space path pointer (e.g., via `argstr` check).  
  - If `path()` returns `false` → abort early with `None`.  
- **On success**:  
  - Return `Some((T_DIR, 0, 0))`, where `T_DIR = 1` (inode type for directory).  
- **Error path**:  
  - Return `None` *iff* `path()` fails *or* internal failure (e.g., `create` fails).  
  - **Crucially**: The Rust translation *must not* simulate `begin_op`/`end_op` or `iunlockput`—these are kernel-transaction concerns handled by the adapter (see §5).

---

### 2. **Control-flow steps (strict order)**  
1. **Call `path()` once** to validate path pointer (mimics `argstr(0, &path) < 0`).  
   - If `false` → `return None`.  
2. **On valid path**: simulate `create(path, T_DIR, 0, 0)`.  
   - *Note*: Since Rust cannot run the C `create()` directly, this step is delegated to the **adapter** (see §4).  
   - The adapter must ensure inode creation failure is reported as `None`.  
3. **Return `Some((1, 0, 0))`** — *not* `Some((T_DIR, 0, 0))` — since `T_DIR` is `1`.  

> 🔑 **Key deviation from C**: The Rust wrapper *does not* perform `begin_op`, `end_op`, or inode cleanup. These are kernel-transaction responsibilities handled by the syscall adapter.

---

### 3. **Integer types & bounds**  
| Symbol       | Type     | Width | Constraint                     |
|--------------|----------|-------|--------------------------------|
| `T_DIR`      | `i16`    | 16    | Fixed to `1`                   |
| `major`/`minor` | `i16` | 16    | Always `0` (for `mkdir`)       |
| Return tuple | `(i16, i16, i16)` | — | `Some((1, 0, 0))` on success |

---

### 4. **Ownership & safety rules**  
- `path: impl FnOnce() -> bool`:  
  - Takes ownership of the closure *once*.  
  - Closure must not be called more than once (enforced by `FnOnce`).  
  - Closure’s `true`/`false` maps 1:1 to `argstr` success/failure.  
- **No heap allocation** inside `sys_mkdir` — all memory managed by caller (e.g., user buffer validation).  
- **No panic** on error: `None` is the sole error signal.  

---

### 5. **Adapter vs. generated function responsibility**  
| Responsibility                | Handled by `sys_mkdir`? | Handled by **kernel adapter**? |
|-------------------------------|--------------------------|--------------------------------|
| Path validation (`argstr`)    | ✅ (via `path()`)        | —                              |
| Filesystem transaction (`begin_op`/`end_op`) | ❌ | ✅ (before/after this syscall) |
| Inode creation (`create`)     | ❌ (delegated)           | ✅ (returns `Option<Inode>`)   |
| Inode unlock/put (`iunlockput`) | ❌ | ✅ (after `create` succeeds)   |
| Return value encoding         | ✅ (`Some((1,0,0))`)     | —                              |

> 📌 **Note**: The adapter must guarantee:  
> - `create` failure (e.g., path exists, permissions, disk full) → `sys_mkdir` returns `None`.  
> - Successful `create` → adapter does `iunlockput`, and `sys_mkdir` returns `Some(...)`.

---

### 6. **Edge cases to check**  
- `path()` returns `false` *on first call* → `None`.  
- `path()` panics or leaks resources: **contract violation** (caller must handle).  
- `create` internally fails (e.g., `namei` error, no space) → adapter sets `ip = null` → `sys_mkdir` returns `None`.  
- `T_DIR` hardcoded as `1` (do not resolve from C header).  
- No overflow risk (all values are small constants).  

---

### 7. **Typed skeleton (do not implement body)**  
```rust
pub fn sys_mkdir(path: impl FnOnce() -> bool) -> Option<(i16, i16, i16)> {
    // 1. Validate path
    if !path() {
        return None;
    }

    // 2. Delegate inode creation to adapter
    //    Adapter must handle: transaction safety, create(), iunlockput()
    //    Returns Some(inode_type, major, minor) on success; None on failure
    //    Type: (i16, i16, i16)
    // TODO: Call adapter here
    // let result = kernel_create_dir(...)?;
    // result

    // Placeholder (to be replaced in pass 2):
    None
}
```

> ✅ **Next step**: In a second request, fill the adapter call and implement `Option` unwrapping for success.  
> 📝 **Remember**: *Do not* implement transaction logic here — that belongs in the syscall handler wrapper.
