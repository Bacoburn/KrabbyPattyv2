**Translation Brief #5: `releasesleep()`**

1. **C Behavior to Preserve**  
   - Function signature in C: `void releasesleep(void);`  
   - Performs two atomic updates while holding an internal spinlock:  
     - Sets `locked = false`  
     - Sets `owner = 0` (zero = no owner)  
   - After releasing the spinlock, it wakes up all waiting processes (e.g., via `wakeup()`).  
   - No input arguments.  
   - **No direct return value in C**, but the Rust wrapper must expose the *final state* of the internal fields (`locked`, `owner`) as a `(bool, i32)` tuple.

2. **Rust Contract for `pub fn releasesleep() -> (bool, i32)`**  
   - Return value: `(new_locked: bool, new_owner_pid: i32)`  
     - `new_locked` must be `false`  
     - `new_owner_pid` must be `0` (type `i32`, width = 32-bit signed)  
   - Side effects must mirror C:  
     - Acquire internal spinlock (e.g., via `spinlock::lock()`)  
     - Update shared state atomically under lock  
     - Release spinlock  
     - Wake up sleepers (e.g., `wakeup(&SLEEPCHAN)`)  
   - **Guarantee**: Return values reflect the *post-update* state.

3. **Integer & Type Constraints**  
   - `owner` field is `i32` (PID width: 32-bit signed; 0 = no owner).  
   - `locked` is `bool` (1-bit truth value, represented as Rust `bool`).  
   - Spinlock type is assumed to be `spinlock::Spinlock` (or similar), with `lock()`/`unlock()` semantics.

4. **Ownership & Safety Rules**  
   - All access to `locked` and `owner` must be interior-mutable (e.g., `UnsafeCell` or `spinlock::Locked<T>`) and guarded *only* by the spinlock.  
   - No raw pointer dereferences outside `unsafe` blocks.  
   - `wakeup()` must be called *after* spinlock is released (to avoid deadlock).  
   - Rust must not assume `wakeup()` is infallible — but the C kernel may treat it as side-effect-only; so treat it as `unsafe extern "C" fn wakeup(*const c_types::c_void)`.

5. **Edge Cases & Checks**  
   - Ensure `owner == 0` is written *even if* prior owner was non-zero (i.e., unconditional write).  
   - Ensure `locked` is always `false` after return.  
   - Must not panic or return early: control flow must *always* proceed to `wakeup()` and return `(false, 0)`.  
   - If spinlock acquisition fails (e.g., double-lock), behavior is undefined per C — Rust may `panic!()` or abort (documented in adapter).

6. **Adapter Responsibilities (kernel-level glue)**  
   - Provide access to shared internal state (e.g., `static SLEEP_STATE: Locked<State> = ...`)  
   - Implement `pub fn releasesleep()` as the *only* entry point exposing this behavior  
   - Implement `wakeup()` FFI call (if needed)  
   - Ensure `SLEEPCHAN` address is `*const c_types::c_void` (e.g., `&SLEEP_STATE as *const _ as *const c_void`)

7. **Generated Function Responsibilities**  
   - Acquire spinlock  
   - Perform write updates (no reads needed for return — values are static)  
   - Release spinlock  
   - Call `wakeup()`  
   - Return `(false, 0)` — *not* read from memory, but *logically* correct per spec  
   - Mark as `unsafe` only if direct FFI/wakeup calls require it (else `safe`)

---

**Typed Skeleton (to be filled in second pass):**
```rust
use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicI32, Ordering};

// Adapter-provided: internal state
// static SLEEP_STATE: spinlock::Locked<SleepState> = ...

// FFI (may be defined by adapter)
extern "C" {
    fn wakeup(chan: *const c_void);
}

// Rust signature per spec
pub fn releasesleep() -> (bool, i32) {
    // 1. Acquire spinlock
    // 2. Write `locked = false`, `owner = 0`
    // 3. Release spinlock
    // 4. Call wakeup()
    // 5. Return (false, 0)
    unimplemented!()
}
```
