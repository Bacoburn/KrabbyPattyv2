**Translation Brief for `kinit1` (xv6-style early allocator initialization)**

1. **Function Signature & ABI**
   - `pub fn kinit1(init_lock: impl FnOnce(), set_locking: impl FnOnce(bool), add_pages: impl FnOnce())`
   - Return type: `()` (unit).
   - No `unsafe` keyword required at the function boundary (calls are inherently side-effectful via closures, but *not* FFI).
   - Parameters are consumed exactly once via `FnOnce`—no re-use, no cloning.

2. **Control-Flow Sequence (Strict Order)**
   - Step 1: Call `init_lock()`. This closure corresponds to `initlock(&kmem.lock, "kmem")` in xv6 C.
   - Step 2: Call `set_locking(false)`. This corresponds to `lock(&kmem.lock)` → `kmem.lock.locking = 0`. *Locking must remain disabled* during early allocation.
   - Step 3: Call `add_pages()`. This closure corresponds to `addmem`/`kfreerange` calls on the early kernel memory region (e.g., `_start` to `end`).

3. **C Behavior to Preserve**
   - `init_lock`: Initializes the spinlock (e.g., zeroing `kmem.lock`, setting name). Must run *first*.
   - `set_locking(false)`: Disables lock-verification (e.g., sets `kmem.lock.locking = 0`). Must run *after* `init_lock`, *before* `add_pages`.
   - `add_pages`: Registers physical memory range (e.g., low RAM above identity map) into the freelist. Must run *last*.
   - No locking is re-enabled; subsequent allocations use unlocked freelist operations.

4. **Edge Cases & Checks (in generated impl)**
   - **No reordering**: Implement strictly `init_lock(); set_locking(false); add_pages();`.
   - **One-shot consumption**: Closures must not be called more than once (enforced by `FnOnce`).
   - **Panic safety**: If any closure panics, later closures are *not* executed (default Rust behavior for `FnOnce`).
   - **No lock verification during early init**: Ensured by explicit `set_locking(false)`.

5. **Ownership & Bounds**
   - `init_lock`, `set_locking`, `add_pages` are *owned* by the function and dropped after use.
   - No raw pointers, no `unsafe` in the signature; closure bodies may contain `unsafe`, but that is outside this layer.

6. **Responsibility Split**
   - **Adapter (caller)**: Provides closures that correctly model the C semantics (e.g., `init_lock` calls `initlock`, `set_locking(false)` zeroes `locking`, `add_pages` adds physical ranges). The adapter must ensure `add_pages` does not use locking (since it’s disabled).
   - **Generated function**: Guarantees the *order*, *once-only* invocation, and *non-reentrancy* of the sequence. Does *not* interpret the closure side effects.

7. **Typed Skeleton (Body Left Blank)**

```rust
pub fn kinit1(
    init_lock: impl FnOnce(),
    set_locking: impl FnOnce(bool),
    add_pages: impl FnOnce(),
) {
    // TODO: Call closures in strict order:
    // 1. init_lock()
    // 2. set_locking(false)
    // 3. add_pages()
}
```

> **Note**: The second-pass implementation will fill in the body with the three ordered calls. No loops, no error handling, no early exits—just sequential `FnOnce` invocation.
