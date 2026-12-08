**Translation Brief #1: `sys_open` → `pub fn sys_open<T, F>(...) -> Option<(F, bool, bool)>`**

---

### 1. **Control-Flow Steps & Rust Semantics**

| Step | C Behavior | Rust Translation & Responsibilities |
|------|------------|--------------------------------------|
| **1. Parse arguments** | `argstr(0, &path)`, `argint(1, &omode)` → fail on error | *Not part of `sys_open` body*. Assumes caller provides `mode: i32` directly. `path` is abstracted away — `acquire` handles path-based lookup/creation. |
| **2. `begin_op()`** | Begins filesystem transaction (atomic commit on success) | *Handled by adapter*: The *entire* block from here to `end_op()` must be atomic — e.g., via RAII guard or scope-wrapped commit/rollback. |
| **3. `omode & O_CREATE` branch** | Calls `create(path, ...)` → returns locked inode; may fail (returns `0`) | `acquire(true)` is called iff `(mode & O_CREATE) != 0`. Must return `(T, bool)` where `T` is the acquired token (e.g., `InodeRef`), `bool` = `is_dir`. Must handle `T_DIR` case in `create` logic. |
| **4. `!O_CREATE` branch** | `namei(path)` → `ilock(ip)` → if `ip->type == T_DIR && omode != O_RDONLY`, `iunlockput` + fail | `acquire(false)` if no `O_CREATE`. Must return `(T, bool)`; `bool` = `is_dir`. *Reject* if `is_dir && mode != O_RDONLY` — return `None`. **Do not call `allocate_fd` in this case.** |
| **5. Error checks & allocation** | `filealloc()` → `fdalloc(f)` → rollback on failure | `allocate_fd(token: T)` is called *only if* inode acquisition succeeded *and* no directory rejection. If `allocate_fd` returns `None`, caller must trigger rollback (e.g., drop token + end_op). |
| **6. `iunlock(ip)` + `end_op()`** | Unlock inode, commit transaction | *Handled by adapter*: `T` token must own the inode lock; dropping `T` or calling `drop()` (or `release()`) must unlock + end transaction. |
| **7. `f->readable/writable` flags** | Bit tests on `omode` | Compute flags as per spec: `readable = (mode & O_WRONLY) == 0`, `writable = (mode & (O_WRONLY | O_RDWR)) != 0`. Preserve bit tests even for unknown flags. |
| **8. Return** | `return fd` (i.e., `Some((fd, readable, writable))`) | Return `Some((F, readable, writable))`. `F` is the descriptor token (e.g., `F = FileDesc<FdData>`), whose internal state is initialized by `allocate_fd`. |

---

### 2. **Exact Signatures, Types & Contracts**

| Item | Type/Value | Contract |
|------|------------|----------|
| `mode` | `i32` | xv6 `omode`: `0 ≤ mode ≤ 0x3FF`; `O_RDONLY=0`, `O_WRONLY=1`, `O_RDWR=2`, `O_CREATE=0x200`. Any other bits ignored except `O_CREATE`. |
| `acquire: impl FnOnce(bool) -> Option<(T, bool)>` | `is_create: bool` | `true` iff `mode & O_CREATE != 0`. Returns `(token, is_dir)`. `token` holds inode lock (exclusive). Must handle `create()` or `namei+ilock` semantics. If directory in non-create branch: `is_dir == true` but `None` returned for non-`O_RDONLY`. |
| `allocate_fd: impl FnOnce(T) -> Option<F>` | `token: T` | Allocates file descriptor; returns `None` on failure (e.g., fd table full). May transfer ownership of `T` into `F`. Must *not* succeed if inode is directory and mode ≠ `O_RDONLY` (handled by `acquire` returning `None` before this step). |
| Return `Option<(F, bool, bool)>` | `(descriptor, readable, writable)` | `readable` = `(mode & O_WRONLY) == 0`, `writable` = `(mode & (O_WRONLY | O_RDWR)) != 0`. `F` is *only* returned on full success. |

---

### 3. **Bounds, Ownership, & Safety Rules**

- **Integer Widths**: All `i32`, no widening/truncation — match xv6’s `int`, `short`.
- **Bounds on `mode`**: No enforcement in `sys_open`; caller must ensure `mode ∈ [0, 0x3FF]`. `O_CREATE=0x200`, `O_RDONLY=0`, `O_WRONLY=1`, `O_RDWR=2`.
- **Ownership Transfer**:
  - `acquire` produces `T` — holds inode lock + reference (like xv6 `struct inode*`).
  - `T` must be *moved* into `allocate_fd`. On failure, `T` is dropped (releasing inode).
  - `F` is the final file descriptor token; `allocate_fd` must initialize it with inode metadata (or defer to adapter).
- **Transaction Safety**:
  - `begin_op()` / `end_op()` are *not* in `sys_open` body — they are handled by the *adapter* (e.g., via RAII guard that calls `end_op()` on `drop()` on success; `rollback` on panic/failure).
  - If `acquire` or `allocate_fd` fails, adapter must ensure `end_op()` is called *before* returning `None`.
  - If `allocate_fd` fails, adapter must ensure inode lock+ref is released (e.g., via `Drop` impl on `T`).
- **Directory Rejection**:
  - Only allowed if `mode == O_RDONLY`.
  - `is_dir` from `acquire` is used to determine rejection.
  - *No* fd allocation in this case — the `allocate_fd` closure must *not* be invoked.

---

### 4. **Adapter vs. Generated Function Responsibilities**

| Responsibility | Adapter | Generated `sys_open` |
|----------------|---------|----------------------|
| Argument parsing (`argstr`, `argint`) | ✅ Pre-parsed as `mode: i32` | ❌ |
| Filesystem transaction (`begin_op`, `end_op`, rollback) | ✅ RAII guard around entire call | ❌ |
| Path resolution / `namei`, `create`, locking | ✅ Inside `acquire` closure | ✅ Closure logic provided by caller |
| Inode `T` drop semantics (unlock, refcount) | ✅ `Drop` impl on `T` or explicit release | ✅ `T` must implement `Drop` or `release` |
| File descriptor allocation (`filealloc`, `fdalloc`) | ✅ Inside `allocate_fd` closure | ✅ Closure provided by caller |
| Flag computation (`readable`, `writable`) | ❌ | ✅ Compute in `sys_open` body |
| Directory mode check (`omode == O_RDONLY`) | ✅ In `acquire` (if no create) or checked before calling `allocate_fd` | ✅ Checked: `is_dir && mode != O_RDONLY → return None` |

---

### 5. Typed Skeleton (Body Left Blank)

```rust
pub fn sys_open<T, F>(
    mode: i32,
    acquire: impl FnOnce(bool) -> Option<(T, bool)>,
    allocate_fd: impl FnOnce(T) -> Option<F>,
) -> Option<(F, bool, bool)> {
    // Step 1: Determine if O_CREATE is set
    let is_create = (mode & O_CREATE) != 0;

    // Step 2: Acquire inode
    let (token, is_dir) = acquire(is_create)?;

    // Step 3: Reject directories unless O_RDONLY
    if is_dir && mode != O_RDONLY {
        // Token dropped automatically here (releases inode)
        return None;
    }

    // Step 4: Allocate fd *only* if inode is valid
    let fd_token = allocate_fd(token)?;

    // Step 5: Compute flags (preserved exactly from C)
    let readable = (mode & O_WRONLY) == 0;
    let writable = (mode & (O_WRONLY | O_RDWR)) != 0;

    Some((fd_token, readable, writable))
}
```

> **Note**:  
> - `O_CREATE`, `O_RDONLY`, `O_WRONLY`, `O_RDWR` are `const` in `i32` (defined elsewhere).  
> - `T` must implement `Drop` (or provide explicit `release()`), to unlock inode.  
> - Adapter ensures `end_op()` is called on both success and early return.  
> - `allocate_fd` must handle `T` ownership move — no clone allowed.

--- 

This brief is ready for the second pass to flesh out the closure semantics and test cases.
