# Translation Brief: xv6 `sys_exit` — C → Rust

---

## 1. Reference C source

```c
// user.c or sysproc.c (xv6)
int sys_exit(void) {
    exit();  // calls userexit → trapexit → freerange, never returns
}
```

---

## 2. Required Rust signature

```rust
pub fn sys_exit(exit: impl FnOnce()) -> i32;
```

- **Parameter:** `exit` — a zero-or-one-shot callback representing the kernel exit operation. `FnOnce` guarantees it is consumed; no partial-move or multi-call concerns.
- **Return type:** `i32` — matches the C `int` return width. Value is `0` on the only reachable return path.

---

## 3. Control-flow steps

| Step | Action | Notes |
|------|--------|-------|
| 1 | Receive `exit: impl FnOnce()`. | |
| 2 | Call `exit()` exactly once. | Must not be called 0 times; must not be called >1 time. |
| 3 | If the call returns, return `0`. | Defensive; in a correct kernel the call does not return. |

**Invariant to verify:** the function has exactly one call site for `exit`, guarded by the type system (no loop, no conditional duplication).

---

## 4. C behavior to preserve

| C property | Rust mapping |
|---|---|
| `exit()` never returns (it frees the address space, then traps back to the scheduler) | In a *correct* kernel the call to `exit` panics / diverges / `!` — the `return 0` is dead code but must still exist for type-checking. |
| Return value is unused by the kernel | We still provide `-> i32` for ABI compatibility with the syscall table. |
| No arguments to the C function | The Rust callback carries all necessary context; no extra parameters needed. |

---

## 5. Bounds, ownership, and safety rules

- **Ownership:** `exit` is moved into the function and consumed. The caller retains no reference. This is enforced by `FnOnce`.
- **No unsafe required inside the generated body** — the function itself is safe Rust. Unsafety lives in the *adapter* that constructs the callback (e.g., capturing a raw PID or pointer).
- **Reentrancy:** Not a concern inside this function; if `exit` panics, unwind safety is the adapter's responsibility.
- **Width:** The return type is `i32` (not `isize`) to match the 32-bit C `int` on x86. If the kernel is 64-bit, the caller (syscall dispatcher) truncates or widens as needed.

---

## 6. Edge cases to check

| # | Edge case | Expected behavior |
|---|-----------|-------------------|
| 1 | Callback diverges (`!`) — normal kernel path | `sys_exit` never returns. The `return 0` line is unreachable but compiles. |
| 2 | Callback panics | Propagates the panic. Whether the kernel aborts or unwinds is an adapter policy decision. |
| 3 | Callback is a zero-sized closure | Must still be callable; no assumption about captured size. |
| 4 | Callback captures a reference to caller stack | Caller must ensure the stack frame outlives the call (trivially true for a direct invocation). |
| 5 | Double call to `sys_exit` from userspace | Second invocation gets a fresh `FnOnce` from the adapter; no stale state leaks between calls. |

---

## 7. Division of responsibilities

| Layer | Responsibility |
|-------|----------------|
| **Kernel adapter** (outside this function) | Constructs the `FnOnce` callback. Captures process ID, pointer to process table, or whatever context `exit` needs. Calls `sys_exit(callback)`. |
| **`sys_exit` generated body** | Calls the callback exactly once; returns `0` if it returns. Contains no unsafe, no global state, no I/O. |

---

## 8. Typed skeleton (body left for second pass)

```rust
/// Mirror of xv6 C `int sys_exit(void)`.
///
/// # Contract
/// - `exit` is called exactly once.
/// - Returns `0` only if the callback unexpectedly returns.
pub fn sys_exit(exit: impl FnOnce()) -> i32 {
    // STEP 1: Invoke the callback exactly once.
    todo!()

    // STEP 2: Return zero (unreachable in a correct kernel).
    // This line must exist for the return type to type-check.
}
```

---

**End of brief.** The second pass should fill in the skeleton body following steps 1–3 exactly, verifying no path calls `exit` more than once and that the return type is satisfied.
