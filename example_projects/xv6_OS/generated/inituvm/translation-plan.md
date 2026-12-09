**Translation Brief #1: `inituvm` → Rust**

1. **Control-flow steps (preserving C semantics):**  
   - **Step 1 (Precondition check):**  
     - Immediately return `false` if `size >= 4096` (i.e., `size >= PAGE_SIZE`, where `PAGE_SIZE = 4096`).  
   - **Step 2–5 (Callback chain, always executed once for `size < 4096`):**  
     - Call `allocate()` once → capture result `alloc_token: T`.  
     - Call `clear(alloc_token)` once (zeroes the allocation).  
     - Call `map(alloc_token)` once (maps the allocation at user address 0).  
     - Call `copy(alloc_token, size)` once (copies `size` bytes from init program into the mapping).  
   - **Step 6 (Final result):**  
     - After all callbacks succeed, return `true`.  
     - *No unwinding on panic:* If any callback panics, the panic propagates (Rust default); no recovery, no `false` return. *(C version likely `panic` or `fatal()` in practice if allocation fails—Rust idiomatic behavior is to propagate. If needed, wrap in `catch_unwind`, but spec says nothing to that effect → assume no panic safety required.)*

2. **Rust signature & type constraints:**  
   ```rust
   pub fn inituvm<T: Copy>(
       size: u32,
       allocate: impl FnOnce() -> T,
       clear: impl FnOnce(T),
       map: impl FnOnce(T),
       copy: impl FnOnce(T, u32),
   ) -> bool
   ```
   - `T: Copy`: token is `Copy`, so it may be passed by value without moved.  
   - `size: u32`: exact width; bounds check uses `>= 4096`.  
   - `allocate: impl FnOnce() -> T`: consumed once.  
   - `clear/map/copy`: all consume their `T` parameter once.  
   - `copy` receives `T` and `size` (same `size` as input).

3. **Bounds & ownership rules:**  
   - `size` *input*: `u32` (no negative values possible; C `int` would be signed, but contract says “size”, so treat as unsigned).  
   - `size >= 4096` is invalid → early return `false`.  
   - `size` may be `0`: valid, still execute callbacks.  
   - Token `T` is owned by each callback (moved); no aliasing.  
   - No side effects on failure *except* early return (precondition reject only). Callbacks themselves may have side effects (but if any panics, panic propagates).

4. **C behavior to preserve:**  
   - Reject physical page allocation if size ≥ 4096 bytes.  
   - For smaller sizes:  
     - Allocate one 4 KiB physical page (even if `size == 0`).  
     - Zero the page (`clear`).  
     - Map page at user virtual address 0 (`map`).  
     - Copy exactly `size` bytes from init program to that mapping (`copy`).  
   - Return `true` if page allocated and initialized; `false` only if size too large (C `inituvm` likely returns 0/1, but spec says return `false`/`true`).

5. **Edge cases to check in implementation:**  
   - `size == 4095` → valid (execute callbacks).  
   - `size == 0` → valid (execute callbacks; `copy` copies 0 bytes).  
   - `size == 4096` → invalid (`false`).  
   - `size > 4096` → invalid (`false`).  
   - Callbacks are *never* called if `size >= 4096`.  
   - All callbacks called *exactly once*, in order, for `size < 4096`.

6. **Responsibility split:**  
   - **Kernel adapter (caller of `inituvm`)** is responsible for:  
     - Providing a `allocate` closure that returns a platform-specific *physical page token* (e.g., `*mut u8`, `PhysPage`, etc.).  
     - Implementing `clear` to zero the page.  
     - Implementing `map` to establish identity (or user-zero) mapping.  
     - Implementing `copy` to copy `size` bytes (e.g., `core::ptr::copy_nonoverlapping`) into the mapped address.  
     - Ensuring token type `T` is `Copy`.  
   - **Generated `inituvm` function** is responsible for:  
     - Enforcing size bound (`size < 4096`).  
     - Ordering and single-execution of callbacks.  
     - Returning `bool` as specified.  
     - *Not* doing any physical allocation itself — delegation to callbacks is core design.

---

**Typed skeleton (body omitted for second pass):**

```rust
pub fn inituvm<T: Copy>(
    size: u32,
    allocate: impl FnOnce() -> T,
    clear: impl FnOnce(T),
    map: impl FnOnce(T),
    copy: impl FnOnce(T, u32),
) -> bool {
    // [Step 1] size guard — early return false
    if /* TODO */ {
        return false;
    }

    // [Steps 2–5] callback chain
    let token = allocate();
    clear(token); // consumes token
    // ... (rest: map, copy)
    // [Step 6]
    true
}
```

Proceed to second pass for body completion.
