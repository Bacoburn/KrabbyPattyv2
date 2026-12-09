**Translation Brief for `myproc`**

1. **Control-Flow Steps** (preserve exact C semantics):
   - *Step 1*: Invoke `disable()` exactly once to disable interrupts (typically via `cli` on x86).  
   - *Step 2*: Invoke `current()` exactly once to obtain a pointer/value representing the current process. This may be `nullptr` (C’s `0`/`NULL`)—the Rust function must accept and return such a value.  
   - *Step 3*: Invoke `restore()` exactly once to re-enable interrupts (typically via `sti`).  
   - *Step 4*: Return the value produced in *Step 2* unchanged, even if it represents a null process (e.g., a null raw pointer).  
   - *Critical guarantee*: `restore()` must run *unconditionally*, even if `current()` panics. Thus `disable()`/`restore()` must be structured via a RAII guard *inside* the adapter, not manually—see §4.

2. **Signature & Types**:
   - `pub fn myproc<T>(disable: impl FnOnce(), current: impl FnOnce() -> T, restore: impl FnOnce()) -> T`
   - `T`: Opaque, platform-specific process reference type (e.g., `*const Proc` or `NonNull<Proc>`), but *generic* to allow both pointer and non-pointer representations (e.g., an integer tag).  
   - Integer widths: Not applicable—`T` is opaque. However, if `T` is a pointer, use `*const c_void` or similar via `std::ffi` if interoperating with C, but the *contract* says *return `T` unchanged*, so no conversion.  
   - Bounds/ownership: `T` is returned by value; no ownership transfer occurs. The caller retains all ownership semantics. `current()` may return a null value (i.e., `0` or null pointer) representing no process.

3. **C Behavior to Preserve**:
   - `disable()` and `restore()` are C functions/macros for interrupt control (e.g., `cli(); sti();`). They must execute *exactly once*, in order, with no early exit.  
   - `current()` may be `0` (C null) — the return value must reflect that.  
   - Interrupts must be disabled *only* across the `current()` call. `restore()` must run *after* `current()` completes, regardless of success or panic.  
   - No side effects beyond interrupt control and the return of `T`.

4. **Edge Cases & Checks**:
   - *Null process*: If `current()` returns `null` (C), Rust must preserve it—no `unwrap`, no transformation.  
   - *Panic safety*: If `current()` panics, `restore()` *must still run*.  
     → **Implement via RAII guard**: `disable()` is called first, then a guard object wraps `restore()`, then `current()` is called, then guard is dropped.  
   - *Callback reentrancy*: `disable()`/`restore()` must *not* be called more than once. `current()` is called exactly once.  
   - *Ordering*: `restore()` must not precede `current()`.  
   - *Zero-cost*: Use `ManuallyDrop` or `Drop` trait only as needed; avoid heap allocation.

5. **Responsibility Separation**:
   - **Adapter (`myproc` body)**:  
     • Ensures `disable()` runs first.  
     • Registers `restore()` for later invocation via RAII (e.g., `scopeguard`, or custom `Drop` struct).  
     • Calls `current()`, then drops the guard (invoking `restore()`), then returns the result.  
   - **Caller (external C code)**:  
     • Provides correct `disable()`/`restore()` semantics (hardware-level interrupt control).  
     • `current()` must be safe to call with interrupts disabled.  
     • Handles semantics of `T`, including null-process interpretation.

6. **Typed Skeleton** (body omitted):
```rust
use core::mem::ManuallyDrop;

pub fn myproc<T>(
    disable: impl FnOnce(),
    current: impl FnOnce() -> T,
    restore: impl FnOnce(),
) -> T {
    // TODO: call disable() once
    // TODO: set up RAII guard to run restore() on scope exit
    // TODO: invoke current(), store result
    // TODO: drop guard (invokes restore())
    // TODO: return result
    unimplemented!()
}
```
*Note*: Use `scopeguard::defer!` if allowed (but for kernel use, prefer a minimal, custom `Drop` type to avoid external deps).
