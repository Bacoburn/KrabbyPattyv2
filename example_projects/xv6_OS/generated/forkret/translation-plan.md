**Translation Brief #1: `forkret` Control-Flow & Contract Specification**

**Purpose**: Translate the xv6 x86 kernel `forkret()` C function (used as a trampoline after process fork, to initialize kernel state for the first user process) into a Rust `pub fn` with safe, explicit ownership and callback sequencing—*without* reimplementing C kernel logic, only orchestrating it.

---

### 1. **C Behavior to Preserve** (from `forkret` in `proc.c`)
```c
void forkret(void) {
    lock_release(&filetable.lock);
    if (first) {
        initsafe();      // (or init_inodes equivalent)
        initlog();       // (or init_log equivalent)
    }
}
```
- **`first`**: a *static global bool* (set once, before `forkret` called), checked *once*.
- **`lock_release(&filetable.lock)`**: releases a kernel lock *once*, unconditionally.
- **Initializer side effects**: `initsafe()` and `initlog()` are one-time initialization routines (idempotent in practice, but called *conditionally* and *at most once*).

In xv6, `forkret` is the *first C function* invoked after switching to a new process’s trap frame (e.g., on return from `fork()`, in the child’s context). It acts as a *post-fork trampoline*.

---

### 2. **Rust Signature & Ownership Rules**
```rust
pub fn forkret(
    unlock: impl FnOnce(), 
    first: impl FnOnce() -> bool,
    init_inodes: impl FnOnce(), 
    init_log: impl FnOnce(),
)
```
- All arguments are **consumed exactly once**, in specified order.
- `unlock()` must be called *before* `first()` — no early return or panic without ensuring `unlock` ran (unless panic safety is handled externally, e.g., via `catch_unwind` or is-invariant-invariants).
- `first()` is called *exactly once*; its result is consumed *once* and not re-used.
- `init_inodes()` and `init_log()` are called *at most once each*, and *only if* `first()` returned `true`.
- **No re-entrancy**, no concurrent calls to `forkret` (enforced by caller, e.g., via `static mut bool` or `OnceLock` outside this function).
- **No `unsafe` inside `forkret`** — only unsafe if invoked from unsafe context (e.g., by the kernel adapter).

---

### 3. **Control-Flow Steps (Algorithm)**  
1. **Invoke `unlock()` once**, unconditionally, before any other callback.  
   - *Rationale*: mirror `lock_release(&filetable.lock)`. Must happen *before* checking `first`, even if `first()` panics (caller must ensure `catch_unwind` or similar if needed).  
2. **Invoke `first()` once**, capture its `bool` result.  
   - *Rationale*: mirror `if (first)` check; consumes the one-time flag.  
3. **Conditional initialization**:  
   - If `first()` returned `true`:  
     a. Invoke `init_inodes()` once.  
     b. Invoke `init_log()` once.  
   - Else (`false`): skip both.  
4. Return — `forkret` is `void`-like in C → in Rust, `fn` returns `()`.  

No other outcomes (e.g., no error handling in `first()`—assumed infallible `bool` return per contract).

---

### 4. **Bounds & Safety Constraints**
- **`FnOnce` guarantee**: No move-after-use; each callback runs exactly once. Compiler enforces this.
- **No panics inside callbacks** unless caller handles `panic_unwind`; `forkret` itself must *not* `catch_unwind` (keeps `unsafe` out).
- **No mutable statics in `forkret`**: `first` state, lock state, etc., are *externalized* to caller via callbacks. `forkret` is pure *orchestration*.
- **Stack frame safety**: `forkret` must not rely on `#[naked]`, custom stack, or non-SCIP (single-call-init-panic) properties beyond what `impl FnOnce` gives.

---

### 5. **Responsibility Split**
| Component                 | Responsibility in `forkret` |
|---------------------------|------------------------------|
| **Generated Rust `forkret`** | *Only* sequence callbacks per above control flow. No memory management, no I/O, no system calls. |
| **Kernel adapter**        | • Provides `unlock()` as a closure capturing `&mut FileTableLock` and calling C `lock_release`.<br>• Provides `first()` as a closure reading C `extern static first: c_int` (or `bool`) and converting to `bool`.<br>• Provides `init_inodes()` and `init_log()` as wrappers around C `initsafe()` / `initlog()`.<br>• Ensures *only one* `forkret` call per trap return (via caller-side guards, e.g., `Once` in Rust or global `first` set once). |

---

### 6. **Edge Cases to Check (in caller, not `forkret` body)**
- ❗ `first` is only set *once* before any `forkret` call (ensured by adapter’s use of `Once` or atomic `store`/`load`).  
- ❗ `unlock` must not be re-acquired before `init_inodes`/`init_log`—but `forkret` doesn’t hold locks; only releases it.  
- ❗ If `first` is `false`, *no* inode/log init must occur (to avoid duplicate setup).  
- ❗ No double-call of `unlock`/`first`/inits by caller’s closure captures (enforced by `FnOnce`).  

---

### 7. **Typed Skeleton (Rust)**
```rust
pub fn forkret(
    unlock: impl FnOnce(),
    first: impl FnOnce() -> bool,
    init_inodes: impl FnOnce(),
    init_log: impl FnOnce(),
) {
    // Step 1: unlock first
    unlock();

    // Step 2: evaluate first flag
    let should_init = first();

    // Step 3: conditional init
    if should_init {
        init_inodes();
        init_log();
    }
}
// (return implicit `()` at end)
```

> ✅ **No explicit panic guards, no `unsafe`, no manual state tracking.**  
> The *caller* must guarantee `unlock` is safe to call *before* `first`, and that the closure captures ensure the C contract (e.g., `first` is not reset mid-call).

---

Next step: Provide the actual implementation of the callbacks (e.g., `impl FnOnce` closures) in Rust, wrapping C externs, *after* verifying this control-flow spec is acceptable.
