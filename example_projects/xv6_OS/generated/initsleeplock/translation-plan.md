**Translation Brief #1: `initsleeplock` Small C-to-Rust Adapter**

---

### **1. Purpose & Contract**

- **Function Name**: `initsleeplock`
- **Rust Signature (Final Target)**:  
  ```rust
  pub fn initsleeplock<T>(
      name: T,
      init_spinlock: impl FnOnce(),
      assign: impl FnOnce(T, u32, i32),
  )
  ```
- **C Behavior to Preserve**:  
  A kernel-level `initsleeplock` function that:
  1. Initializes the embedded `spinlock_t` inside a `sleeplock_t`.
  2. Calls `assign(name, locked=0, pid=0)` exactly once.
  3. Uses the original `name` token (i.e., *not* a copy or `&str`—it's a raw C string pointer or opaque token).
  4. **No ownership transfer**: C retains ownership of:
     - the `sleeplock_t` structure,
     - the `name` pointer (i.e., the `name: T` is borrowed, not consumed),
     - the inner spinlock name field.

> ⚠️ **Key constraint**: `T` must *not* be moved, dropped, or aliased mutably during `initsleeplock`.  
> This implies `T` must be `Copy + !Drop`, or `&str`/`*const c_char`—*but* the contract specifies `T` is passed *by value* to `assign`, so it must be something like `*const c_char` or `u32` (e.g., a C string pointer cast to integer).

---

### **2. Execution Control Flow**

1. **Assert preconditions** (debug-only; not required in production, but good for safety):
   - `init_spinlock` and `assign` are non-null closures (already guaranteed by `FnOnce`).
2. **Call `init_spinlock()` exactly once** — initializes the embedded spinlock.
3. **Call `assign(name, 0u32, 0i32)` exactly once** — passes:
   - the original `name` token,
   - `locked = 0` (u32: false),
   - `pid = 0` (i32: unowned).
4. Return (void, no result needed; this is a constructor).

> 🔄 *No error handling*: Assume all side effects succeed (xv6 kernel rarely returns errors in init routines).

---

### **3. Type & Ownership Rules**

| Component | Rust Type | Role | Constraints |
|-----------|-----------|------|-------------|
| `name: T` | generic | borrowed token (e.g., `*const c_char`, `u32`) | Must be *movable but not dropped* — best if `T: Copy`. |
| `init_spinlock: impl FnOnce()` | closure | side-effect-only init | Called exactly once, no inputs/outputs. |
| `assign: impl FnOnce(T, u32, i32)` | closure | final setup hook | Receives `T` *by value* — `T` is *consumed* here. |
| Return | `()` | no result | — |

✅ **Guaranteed**:
- `name` is passed *once* to `assign`.
- `init_spinlock()` is called *before* `assign`.
- `T` is not dropped before `assign` is called (because `assign` consumes it).
- No aliasing or mutation of `name` before `assign`.

❌ **Forbidden**:
- Moving or mutating `name` after `init_spinlock()` and before `assign`.
- Calling either closure more than once.

---

### **4. Edge Cases & Checks**

| Case | Handling |
|------|----------|
| `name` is `NULL` (C) | Handled at call-site (C side); Rust sees it as a `0` pointer (e.g., `0 as *const c_char`). No Rust-level null check needed unless specified. |
| Panic in `init_spinlock()` or `assign()` | Rust behavior: propagates panic. If xv6 panics, it’s a fatal error — acceptable. |
| `T` is not `Copy` | Not allowed — `assign` expects to *move* `T`, but `name` must remain valid until then. So `T` *should* be `Copy` in practice (e.g., `u32`, `*const c_char` cast to `u32`, etc.). |
| Nested/recursive calls | Impossible — closure called once and `T` consumed in `assign`. |

---

### **5. Responsibilities Split**

| Responsibility | Who Handles |
|----------------|-------------|
| **Allocating/owning sleeplock structure** | C (outside this function) |
| **Embedding `spinlock_t` inside `sleeplock_t`** | C (layout guaranteed by struct def) |
| **Initializing spinlock** | `init_spinlock()` callback (Rust → C side effect) |
| **Ensuring `assign` is called with exact `locked=0, pid=0`** | Rust (hardcoded values) |
| **Passing `name` token unchanged to `assign`** | Rust (by-move of `name` into `assign`) |
| **Memory safety of `name` usage** | Rust (no deref in Rust; `T` is opaque to Rust; safety is in C side of `assign`) |

---

### **6. Typed Skeleton (Rust)**

```rust
pub fn initsleeplock<T: /* ? */>(
    name: T,
    init_spinlock: impl FnOnce(),
    assign: impl FnOnce(T, u32, i32),
) {
    // 1. Initialize inner spinlock (side effect)
    init_spinlock();

    // 2. Configure sleeplock with lock=0, pid=0
    assign(name, 0u32, 0i32);
}
```

> 🔧 **Notes for second pass**:
> - Decide on `T` bounds. In practice, `T = *const c_char` (C string), so `T: Copy` (ptr is `Copy`).  
>   → Suggest: `T: Copy` to permit safe passing to `assign`.
> - If `T` is non-`Copy`, use `std::ptr::read` to move it, but risk double-drop unless careful.
> - xv6 `sleeplock.c` uses `strcpy` on `lk->name`, but Rust wrapper does *not* copy — `assign` must handle the raw pointer itself.

--- 

Ready for next pass (implementation with concrete `T = *const c_char`).
