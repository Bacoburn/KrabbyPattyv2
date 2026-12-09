# Translation Brief: `pinit` — xv6 Process Table Initializer

## 1. Context and Purpose

In the C xv6 kernel, `pinit` is called once during boot to initialize the process table (`ptable`). It:

- Declares the static `ptable` array (owned by C kernel infrastructure).
- Initializes the spinlock guarding `ptable`.
- Calls `picsetmask`, `initlock`, etc.

The Rust translation provides a **generic entry point** that the C side (or an adapter) invokes to wire up the process-table subsystem. The function receives an opaque lock token and a callback that performs the actual initialization, keeping the Rust side free of assumptions about the C lock type.

---

## 2. Control-Flow Steps

| Step | Description |
|------|-------------|
| 1 | Accept `lock` by value (consumes the token; ensures single use). |
| 2 | Obtain a `&'static CStr` pointing at the C string `"ptable"`. This is a compile-time constant (`c"ptable"`), so it lives in `.rodata` with `'static` lifetime — no allocation needed. |
| 3 | Call `init` exactly once, passing `(lock, c"ptable")`. `init` is `FnOnce`, so it consumes the lock token and the name — ownership transfers to the callback. |
| 4 | Return `()`. The process table is now initialized; subsequent xv6 subsystems may call `picalloc`, `pidalloc`, etc. |

There is **no error path** in this function. Any failure (e.g., out of memory) is handled inside `init` / the C layer.

---

## 3. Type Signatures and Integer Widths

```rust
/// Entry point for process-table initialization.
///
/// # Type parameters
/// - `T`: the lock type (e.g., `Spinlock`, `irqsave Spin`, or any token type).
///
/// # Ownership
/// - `lock` is moved in; the caller must not use it afterward.
/// - `name` is provided as `&'static CStr`; the callee may not free it.
pub fn pinit<T>(
    lock: T,
    init: impl FnOnce(T, &'static core::ffi::CStr),
)
```

| Item | Width / Type | Notes |
|------|-------------|-------|
| Return type | `()` | No value returned. |
| `T` (lock) | Caller-defined | Opaque to this function; moved through. |
| Name string | `&'static CStr` | Backed by the literal `c"ptable"` (8 bytes including NUL in UTF-16 / 7+1 in C str). No heap allocation. |

---

## 4. Bounds, Ownership, and Safety Rules

1. **Single-call guarantee**: `init` is `FnOnce` — the type system enforces exactly one invocation.
2. **Lock consumed**: `T` is passed by value and forwarded into `init`. The caller loses ownership, preventing double-init.
3. **`'static` lifetime on the name**: The string literal guarantees the `CStr` remains valid for the entire program lifetime. No dangling-pointer risk.
4. **No unsafe in this function**: The function body is pure ownership shuffling. Any `unsafe` (e.g., writing to the process table) lives inside the closure supplied by the caller.
5. **Thread safety**: `pinit` is called exactly once during single-threaded boot. No synchronization is needed *within this function*; the lock it initializes is for *later* use by `picalloc`/`picfree`.

---

## 5. C Behavior to Preserve

| C xv6 behavior | Rust equivalent |
|---------------|----------------|
| `static struct proc proc[NPROC];` | Owned by C / kernel adapter; not this function's responsibility. |
| `initlock(&proc_lock, "ptable")` | Done inside the `init` closure supplied by the adapter. |
| Zero-initialized process table | BSS segment (C) or `const` initialization (adapter). |
| Called once during `main()` | Caller guarantees single invocation; `FnOnce` enforces it at the type level. |

---

## 6. Edge Cases to Verify

| # | Edge case | Expected behavior |
|---|-----------|-------------------|
| 1 | `init` panics | The lock is consumed (partially moved into the closure). Panic propagates; kernel should abort. This is acceptable — boot failure is fatal. |
| 2 | Zero-width `T` (e.g., `()`) | Should compile and work — no assumption that `T` is non-zero-sized. |
| 3 | `T: !Send` / `T: !Sync` | Must still work; this function imposes no thread-safety bounds on `T`. |
| 4 | Multiple calls to `pinit` | A second call would need a fresh `T` and a fresh closure. The type system does not prevent this, but the *caller* (boot code) must guarantee it is called once. Document this. |
| 5 | `c"ptable"` locale / encoding | C string literals in Rust are always valid C-compatible bytes. No encoding issue. |

---

## 7. Responsibility Split

| Responsibility | Handled by |
|---------------|------------|
| Declaring the static `proc[NPROC]` array | **Kernel adapter** (C or Rust `static`) |
| Providing the spinlock type and its initialization | **`init` closure** (caller-supplied) |
| Passing the lock token and name string | **`pinit` (this function)** |
| Enforcing single-call semantics | **Caller** (boot sequence) + **type system** (`FnOnce`) |
| Actual lock acquisition / process table mutation | **`init` closure** |

---

## 8. Typed Skeleton (Body Deferred)

```rust
use core::ffi::CStr;

/// Initialize the xv6 process table.
///
/// Consumes the lock token and delegates to `init`, which performs
/// the actual spinlock initialization and any table setup.
///
/// # Arguments
///
/// * `lock` — The spinlock (or equivalent synchronization primitive) that
///   will guard the process table. Ownership is transferred to `init`.
/// * `init` — A one-shot closure receiving the lock and a `&'static CStr`
///   containing the name `"ptable"`. Must initialize the lock and the table.
///
/// # Safety contract
///
/// Must be called exactly once during kernel boot, before any process
/// allocation. Calling it more than once is a logic error in the caller.
pub fn pinit<T>(
    lock: T,
    init: impl FnOnce(T, &'static CStr),
) {
    // DEFERRED TO SECOND PASS:
    //
    // 1. Construct the static CStr name (or use the literal directly).
    // 2. Forward (lock, name) into init.
    // 3. No return value.
}
```

---

## 9. Instructions for the Second Pass

When implementing the body in a follow-up request:

1. Use `c"ptable"` directly (no allocation).
2. Call `init(lock, c"ptable")` — two statements, no branching.
3. Mark the function `#[inline]` if the project convention favors inlining boot-time helpers (optional).
4. Ensure the function compiles under `#![no_std]` (it does — no heap, no alloc).
5. Add a `#[cfg(test)]` unit test (if the project uses hosted tests) that passes a mock lock and a closure asserting the name equals `"ptable"`.
