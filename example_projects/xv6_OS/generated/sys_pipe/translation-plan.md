**Translation Brief #1: `sys_pipe` (C-to-Rust)**  
*Prepared for second-pass implementation*

---

### 1. **Purpose & Contract**
Implement the xv6 `sys_pipe` system call in safe Rust, preserving its **exact control flow and error semantics**.  
The function returns `bool` indicating **success (`true`) or failure (`false`)**.  
- On success: two file descriptors (read, write) are *published* via the `allocate_*` closures.  
- On failure: *no* descriptors are published, and the underlying pipe resources (`rf`, `wf`) are closed.  
- **Ownership**: The kernel (C side) owns the pipe file objects; Rust only manages *allocation logic*.

---

### 2. **Rust Signature**
```rust
pub fn sys_pipe(
    allocate_read: impl FnOnce() -> i32,
    allocate_write: impl FnOnce() -> i32,
) -> bool
```

- `allocate_read()` and `allocate_write()` are **closures provided by the kernel adapter**.
- They return `i32` (x86 file descriptor type), where:
  - `>= 0` → valid descriptor,
  - `< 0`  → allocation failure (e.g., no free fd).
- **Constraints**: C owns the file descriptors; Rust must *not* assume ownership of descriptors.

---

### 3. **Step-by-Step Control Flow**

| Step | Action | Rust Behavior | Edge Cases / Checks |
|------|--------|---------------|---------------------|
| 1 | **Call `allocate_read()` first** | Call `allocate_read()`. | If returns `< 0`, *immediately* return `false`. Do *not* call `allocate_write()`. |
| 2 | **On `read` success, call `allocate_write()`** | Only if `read_fd = allocate_read() >= 0`, call `allocate_write()`. | If `write_fd = allocate_write() < 0`, *rollback*: <br> - Simulate `myproc()->ofile[read_fd] = 0` (no-op in Rust; just ignore) <br> - *Do not* publish `read_fd`. <br> - Return `false`. |
| 3 | **Publish both descriptors on success** | Return `true` **iff** both `read_fd >= 0` and `write_fd >= 0`. | `0` is a *valid* descriptor (do *not* reject it). |
| 4 | **Resource cleanup on failure** | The *caller* (C side) is responsible for `fileclose(rf)`/`fileclose(wf)` after `sys_pipe` returns `false`. Rust does *not* touch file objects. | Rust *must not* call `fileclose` — C’s rollback logic (in original C) handles it. |

> 🔍 **Critical Note**: The Rust wrapper *does not* know about `struct file*` or call `pipealloc()`. That is handled by the kernel adapter *before* `sys_pipe` is invoked. This function only orchestrates descriptor allocation *and rollback* if `write` allocation fails.

---

### 4. **Integer Types & Bounds**
| Type | Width | Role |
|------|-------|------|
| `i32` | 32-bit signed | File descriptor values (`fd0`, `fd1`). |
| `bool` | 1-bit (but `u8` in practice) | Return success/failure. |

- `fd0`, `fd1` must be checked as `>= 0` for validity (C convention).
- No bounds checks beyond sign (e.g., `fd < MAXFD` is handled by `fdalloc` in C).

---

### 5. **Ownership & Safety Rules**
- **No unsafe code** required in the *core logic* (only if adapter passes raw pointers — but here it doesn’t).
- `allocate_*` closures must be **called at most once**, in order.
- **No mutation of closure inputs** — closures are `FnOnce`, side-effects are limited to kernel state (fd table, etc.).
- **No leaks**: On failure, Rust *must not* publish any descriptor. It is C’s responsibility to free `rf`, `wf`.

---

### 6. **Adapter Responsibilities (Kernel ↔ Rust)**
| Responsibility | Handled By |
|----------------|------------|
| Call `pipealloc(&rf, &wf)` | **Adapter (C side)** before invoking `sys_pipe` |
| Call `fdalloc(rf)` / `fdalloc(wf)` | **Adapter** via `allocate_read` / `allocate_write` closures |
| Rollback fd table (`ofile[fd0] = 0`) and `fileclose()` | **Adapter (C side)** after `sys_pipe` returns `false` |
| Populate `fd[0]`, `fd[1]` on success | **Adapter** (via `fd` pointer) after `sys_pipe` returns `true` |

---

### 7. **Typed Skeleton**
```rust
pub fn sys_pipe(
    allocate_read: impl FnOnce() -> i32,
    allocate_write: impl FnOnce() -> i32,
) -> bool {
    // 1. Attempt to allocate read descriptor
    let read_fd = allocate_read();
    
    // 2. If read fails, return early
    if read_fd < 0 {
        return false;
    }

    // 3. Attempt to allocate write descriptor
    let write_fd = allocate_write();

    // 4. If write fails, do not publish read_fd; C will clean up
    if write_fd < 0 {
        // Rust does *not* rollback: C will do it (see contract)
        return false;
    }

    // 5. Both succeeded: publish via adapter (C writes to `fd[0]`, `fd[1]`)
    true
}
```

> ✅ **Body is intentionally minimal** — the adapter manages descriptor publication, rollback, and file cleanup.  
> ⚠️ **Do not implement C-style rollback (e.g., setting `ofile[fd] = 0`) in Rust** — that’s the adapter’s job.

---

Proceed to second request with this skeleton.
