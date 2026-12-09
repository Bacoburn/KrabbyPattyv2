**Translation Brief #1: `sys_mknod` (xv6 → Rust)**  
*Target: small C-to-Rust kernel translation; no dynamic memory, no panics; all error paths explicit.*

---

### 1. **Control-flow steps to preserve**  
*(in order; short-circuit on first failure)*  
1. `begin_op()` → start transaction (handled by *kernel adapter*, not the function body).  
2. **Validate `path`**: call `path()`; on `false`, abort (skip next steps).  
3. **Fetch `major`**: call `major()`; on `None`, abort.  
4. **Fetch `minor`**: call `minor()`; on `None`, abort.  
5. **Create inode** via `create(path, T_DEV, major, minor)` → *kernel adapter must provide this as a foreign-callable* (see §4).  
6. If inode creation fails (`ip == NULL`), call `end_op()` (handled by adapter).  
7. Otherwise, `iunlockput(ip); end_op();` (adapter).  
8. Return success: `(0 as i16, major as i16, minor as i16)`.  
9. Return failure: `None`.

> ✅ **Critical**: *Do not* re-execute any `arg*`-like logic inside the function body—**all arguments are deferred via closures**, per spec. The function *must not* evaluate later closures if earlier ones fail.

---

### 2. **Rust signature (exact)**  
```rust
pub fn sys_mknod(
    path: impl FnOnce() -> bool,
    major: impl FnOnce() -> Option<i32>,
    minor: impl FnOnce() -> Option<i32>,
) -> Option<(i16, i16, i16)>
```

- `i32` for major/minor: mirrors `int` in C (32-bit signed on x86).  
- `i16` for return: matches xv6’s `return 0` (0 is `i16(0)` after narrowing) and device type `T_DEV = 3`.  
- **Casting rule**: use `as i16` (C-style truncation), preserving negative values (e.g., `-1 as i16 == -1`, not `0xFFFF`).  
- Return `None` on *any* early failure; success returns `Some((t, m, n))`.

---

### 3. **Bounds & ownership rules**  
| Concern | Rule |
|--------|------|
| **Path validity** | `path()` returns `bool` (C: `argstr` returns `>=0` for success, `0` on failure? *Wait!* — xv6’s `argstr` returns `0` on success, `-1` on failure. So in the brief, `path()` returning `false` = failure, `true` = success). |
| **Integer fetch** | `major()`/`minor()` return `Option<i32>`: `Some(val)` on success, `None` on arg-read failure. |
| **Type safety** | No `unwrap()` or `expect()` allowed. `as i16` is explicit and must not panic. |
| **Ownership** | `create` is *not* part of this function’s body. It is provided by the kernel adapter. This function **does not allocate**, **does not free**, and **does not manage `struct inode***. |
| **Transaction handling** | `begin_op`/`end_op`/`iunlockput` are *outside* the function body — handled by the *kernel adapter* before/after this function is invoked. This function is only responsible for *validation and return value*. |
| **Side effects** | **None** inside this function. Pure *decision + coercion* logic. |

---

### 4. ** Responsibilities split**  
| Part | Adapter responsibility | Generated function responsibility |
|------|------------------------|-----------------------------------|
| `begin_op()` | Call *before* invoking `sys_mknod` | — |
| `argstr(0, &path)` → path validation | Provided as `path()` closure returning `bool` | **Only invoke once**, short-circuit on `false` |
| `argint(1, &major)` → `Option<i32>` | Provided as `major()` closure | **Only invoke if path valid**; abort on `None` |
| `argint(2, &minor)` → `Option<i32>` | Provided as `minor()` closure | **Only invoke if path + major valid**; abort on `None` |
| `create(path, T_DEV, major, minor)` | Provided as external `create_device_inode(...)` call (see below) | **Do not call directly** — *adapter will call it after function returns success*. Function just returns `Some(...)` to signal success. |
| `end_op()` / `iunlockput(ip)` | Called by adapter *if* function returns `Some(...)` (success) or `None` (failure) as appropriate | — |

> 🔗 **Key insight**: In the C code, `create` is *inside* the `if` condition, and `end_op` is called unconditionally in the failure branch *or* after inode operations on success.  
> In Rust, because `create` is provided by the adapter, the function returns the *data needed for creation*, and the adapter decides whether to proceed with `create`.  
> Thus:  
> - `sys_mknod` returns `Some((T_DEV, major, minor))` → adapter calls `create(...)` (if needed), then `iunlockput`, then `end_op`.  
> - `sys_mknod` returns `None` → adapter calls `end_op()` (no inode created).

---

### 5. **Edge cases to check**  
| Case | Handling |
|------|----------|
| `path()` returns `false` | Return `None` immediately; do *not* call `major()` or `minor()`. |
| `path()` succeeds, `major()` returns `None` | Return `None`; do *not* call `minor()`. |
| `path()` + `major()` succeed, `minor()` returns `None` | Return `None`. |
| `path()` + `major` + `minor` all valid, but `create(...)` would fail (e.g., path exists, permissions) | `create` failure is *not* checked in this function — it’s deferred to adapter’s `create` call. However, since `create` isn’t in this function, the function *still* returns `Some(...)`. The adapter will handle `create` failure and call `end_op()`. |
| `major` or `minor` negative | `as i16` preserves sign (C behavior). |
| `major`/`minor` > `i16::MAX` or < `i16::MIN` | `as i16` performs truncation (C-style); spec requires this behavior. |

---

### 6. Typed skeleton (body left for second pass)  
```rust
pub fn sys_mknod(
    path: impl FnOnce() -> bool,
    major: impl FnOnce() -> Option<i32>,
    minor: impl FnOnce() -> Option<i32>,
) -> Option<(i16, i16, i16)> {
    // Step 1: Validate path (returns bool; false => failure)
    if !path() {
        return None;
    }

    // Step 2: Fetch major (Option<i32>; None => failure)
    let major_val = major()?;
    
    // Step 3: Fetch minor (Option<i32>; None => failure)
    let minor_val = minor()?;

    // Step 4: Prepare success tuple: (type=T_DEV=3, major, minor), narrowed to i16
    const T_DEV: i16 = 3;
    // ⚠️ Use `as i16` for narrowing (preserves negative values)
    Some((T_DEV, major_val as i16, minor_val as i16))
}
```

> 📝 **Note**: The `T_DEV` constant is `3`, defined by xv6 as `#define T_DEV 3`. It is *not* computed; it is a fixed literal.  
> **No `create` call is here** — per spec, it is deferred to the *adapter* after this function returns success.

--- 

✅ Ready for second pass to generate the body *if* further refinement is needed (e.g., error logging, unit tests for truncation).
