# Translation Brief: `fileinit`

## 1. Purpose and C behavior to preserve

In the xv6 x86 kernel, `fileinit` acquires a global spinlock, initializes the file-table subsystem, and releases the lock. It is called once during boot with the lock token and a callback that performs the actual C-level file-table initialization.

## 2. Translation strategy

The Rust function is a pure ownership transfer and callback invocation wrapper. It does not perform any locking, indexing, or memory allocation itself — those responsibilities belong to the C side (the `lock` argument) and the `init` closure (which the caller supplies, wrapping the real C initialization).

## 3. Typed skeleton

```rust
/// Translate of xv6 kernel `fileinit`.
///
/// # Parameters
/// - `lock`  – the original lock token (passed through unchanged to `init`).
/// - `init`  – a closure receiving the lock token and the C string `c"ftable"`.
///
/// # Contract
/// `init` is called exactly once.
pub fn fileinit<T>(
    lock: T,
    init: impl FnOnce(T, &'static core::ffi::CStr),
) {
    // Body to be filled in second pass.
}
```

## 4. Detailed rules for the body (second pass)

### 4.1 Call `init` exactly once

The body must invoke `init` once with:

1. `lock` — the same value, moved (not copied/cloned). Ownership is transferred.
2. `c"ftable"` — a `&'static CStr` literal. This is a compile-time constant; no allocation or runtime construction is needed.

### 4.2 Integer widths

None. This function does not manipulate integers. All width concerns belong to the C spinlock type behind `T`.

### 4.3 Bounds and ownership rules

| Value | Ownership flow |
|-------|---------------|
| `lock: T` | Moved into `init`. The caller retains no reference after `fileinit` returns. |
| `&'static CStr` | Borrowed by the closure for its lifetime; `'static` guarantees validity for the program lifetime. |

There is no aliasing concern: `T` is moved once, and the CStr is a shared reference to static data.

### 4.4 Edge cases to verify

- **Panic safety**: If `init` panics, the lock token is poisoned inside the panic unwind. No additional handling is needed in this wrapper — the kernel adapter (caller) is responsible for recovering or aborting.
- **No double call**: `FnOnce` statically prevents calling `init` more than once. No runtime guard is required.
- **No allocation**: The CStr literal is `'static`; ensure no heap allocation is introduced.

### 4.5 What the kernel adapter handles (not this function)

- Actual spinlock acquisition/release.
- File-table array initialization and bounds.
- Supplying the correct lock type for `T`.
- Deciding what to do if `init` panics.

### 4.6 What belongs to the generated function

- Moving `lock` into the callback.
- Constructing the `&'static CStr` reference.
- Calling `init` exactly once.

## 5. Acceptance criteria

After implementation, the function must:

1. Compile with no `unsafe` blocks.
2. Transfer ownership of `lock` to `init` (no clone, no copy).
3. Call `init` exactly once with `c"ftable"`.
4. Return `()` (unit).
