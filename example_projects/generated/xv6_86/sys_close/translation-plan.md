**Translation Brief: `sys_close` (xv6 x86 → Rust)**  
*Version: 1.0 | Target: Safety-critical kernel adapter layer*

---

### 🔹 1. **Overall Contract & Goal**
Map the C `sys_close()` system call into a Rust function with *explicit ownership and control-flow semantics*, preserving:
- **Exact return behavior**: `0` on success, `-1` on failure (mapped to Rust `i32`).
- **Error handling**: Failure occurs iff `argfd(0, &fd, &f) < 0`; in xv6, this happens only if `fd` is out-of-bounds or the file descriptor is unused.
- **Side effects**: `ofile[fd] = 0` (descriptor cleared), `fileclose(f)` (decref + eventual release of `struct file *`).
- **Safety invariant**: `fileclose(f)` must not be called on a null/freed `f`, and `ofile[fd]` must be cleared *before* `fileclose(f)` (critical for xv6’s double-close guard).

In Rust, this is expressed via *destructive inspection* and *single-use* callbacks.

---

### 🔹 2. **Rust Signature & Lifetimes**
```rust
pub fn sys_close(
    lookup: impl FnOnce() -> Option<i32>,
    detach: impl FnOnce(i32),
) -> i32
```
- **`lookup: impl FnOnce() -> Option<i32>`**: Simulates `argfd(0, &fd, &f)` — returns `Some(fd)` on success, `None` on error.
- **`detach: impl FnOnce(i32)`**: Simulates `fileclose(f)` *plus* clearing `ofile[fd]`.  
  → **Responsibility**: The `detach` closure must clear the descriptor *and* perform `fileclose(f)`.  
  → **Rust assumption**: `detach` is only called once *if and only if* `lookup()` returns `Some(fd)`.

**Integer types**:
- All `i32` (x86 kernel ABI: 32-bit integers; xv6 uses `int` for `fd`, return value).

---

### 🔹 3. **Control-Flow Steps**
Numbered steps must be followed *exactly*.

1. **Call `lookup()` exactly once**.  
   - If it returns `None`, skip to step 4 (fail).  
   - If `Some(fd)`, proceed.

2. **Validate `fd`** *(C behavior preserved in adapter)*:  
   - **C invariant**: `argfd` fails *only* if `fd < 0` or `fd >= NOFILE` (typically 16) *or* `ofile[fd] == 0`.  
   - **Rust responsibility**: **Do NOT re-validate here**. `lookup()` is assumed to enforce this *before* returning `Some(fd)`.  
     → *Edge case handled by callee*: `lookup()` ensures `fd` is valid and `ofile[fd]` non-null.

3. **Call `detach(fd)` exactly once**.  
   - **Order matters**: `detach` must clear `ofile[fd] = 0` *before* closing `f`.  
     *(xv6 `fileclose` relies on `ofile[fd] == 0` to avoid double-close.)*  
   - **Ownership**: `detach` consumes the *file reference* implicitly via the `fd` → the kernel adapter must ensure `f` was paired with `fd` at `lookup()` time.

4. **Return `-1` on `None`** (failure path).  
5. **Return `0` after successful `detach(fd)`**.

---

### 🔹 4. **Edge Cases to Check (in `lookup`/`detach`, NOT in `sys_close` body)**
| Case | C behavior | Rust requirement |
|------|------------|------------------|
| `fd < 0` | `argfd` returns `<0` → `sys_close` returns `-1` | `lookup` returns `None` |
| `fd >= NOFILE` | `argfd` fails | `lookup` returns `None` |
| `ofile[fd] == 0` (unused slot) | `argfd` fails | `lookup` returns `None` |
| `fd == 0` (stdin) | Valid, clears descriptor | `detach` called with `0` |
| Double-close (`ofile[fd]` already `0`) | `argfd` fails | *Already handled by `lookup`* |
| Panic in `lookup`/`detach` | N/A (no exceptions in C) | Rust must handle via `catch_unwind` or `panic!` not allowed in kernel |

→ **Rust `sys_close` itself must not add validation**: trust contract of `lookup`/`detach`.

---

### 🔹 5. **Adapter vs. Generated Function Responsibilities**
| Task | Adapter (kernel) | Generated `sys_close` |
|------|------------------|------------------------|
| Validate `fd` bounds | **Yes** (in `lookup`) | **No** |
| Clear `ofile[fd]` | **Yes** (in `detach`) | **No** |
| Call `fileclose(f)` | **Yes** (in `detach`) | **No** |
| Ensure `detach` runs ≤1 time | **Yes** (via `FnOnce` + control flow) | **Yes** (by design) |
| Return `0`/`-1` | **No** (handled in `sys_close` body) | **Yes** |

→ `sys_close` body is *pure control flow*; all side effects delegated.

---

### 🔹 6. **Typed Skeleton (Body to be filled in second pass)**
```rust
pub fn sys_close(
    lookup: impl FnOnce() -> Option<i32>,
    detach: impl FnOnce(i32),
) -> i32 {
    // Step 1: Lookup
    match lookup() {
        // Step 2-3: Valid fd → detach
        Some(fd) => {
            detach(fd);
            0
        }
        // Step 4: Invalid → failure
        None => -1,
    }
}
```

✅ **This skeleton satisfies the contract** for all specified behaviors, including `fd == 0` and failure paths.

--- 

Let me know when you're ready for the second pass (implementation of `lookup`/`detach` behavior or low-level FFI).
