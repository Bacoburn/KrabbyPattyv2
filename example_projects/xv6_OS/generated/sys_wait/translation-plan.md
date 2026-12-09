# Translation Brief: `sys_wait` — xv6 `wait()` syscall (C → Rust)

## 1. Purpose and contract

The xv6 `wait()` syscall blocks the calling process until one of its children exits, then returns the child's exit status (positive), the child's PID (negative, if `wait` cannot find a child), or `-1` (if the caller has no children). The kernel must expose a safe Rust entry point whose caller supplies the blocking/polling primitive as a closure, keeping the closure's semantics opaque to the kernel itself.

## 2. Public signature

```rust
pub fn sys_wait(wait: impl FnOnce() -> i32) -> i32;
```

- **Parameter `wait`**: a zero-argument closure that may block the calling thread/process. It is called **exactly once** per invocation of `sys_wait`. Its return type is `i32` (signed 32-bit).
- **Return type**: `i32`. The value returned by `sys_wait` is the **exact** `i32` produced by calling `wait`. No clamping, masking, or re-interpretation occurs.

## 3. Control-flow steps

| # | Step | Detail |
|---|------|--------|
| 1 | Accept closure | `sys_wait` receives `wait: impl FnOnce() -> i32`. |
| 2 | Call once | Invoke `wait()` exactly one time. Do not cache, retry, or loop. |
| 3 | Return result | Return the `i32` value from step 2 unmodified. |

There are no additional guards, no error paths, and no side effects in the generated function itself. The entire function body is: call the closure, return its result.

## 4. Integer widths and signedness

- C type: `int` (signed 32-bit on x86 / xv6 target).
- Rust type: `i32`.
- No widening or narrowing. `wait` already returns `i32`; the return type is `i32`.
- Preserve **all** sign bits: a return of `-1` must remain `-1`, not become `4294967295`.

## 5. Bounds and ownership rules

- **Ownership**: `wait` is consumed (it is `FnOnce`). After `sys_wait` returns, the closure cannot be called again—Rust enforces this at compile time.
- **No heap allocation**: the closure is passed by value; the generated function must not box it.
- **No shared state**: `sys_wait` must not store the closure in any static, thread-local, or heap location.

## 6. C behavior to preserve

In xv6's C kernel (`syscall.c` / `proc.c`), `sys_wait`:
1. Calls `argint(0, &n)` to read an argument from user space (not relevant here—our Rust function abstracts the argument away).
2. Calls `wait(&pid)` which blocks, sleeps the process, and returns `0` on success, `-1` if no children.
3. Formats the result as a string for user-space output.

Our Rust `sys_wait` simplifies this: the C-side argument marshaling and output formatting are the responsibility of the **kernel adapter** (see §7). The generated Rust function is a pure pass-through wrapper.

## 7. Responsibility split

| Responsibility | Owner |
|---|---|
| Reading syscall arguments from user space (`argint`) | Kernel adapter (C or FFI shim) |
| Formatting the return value into a user-space string | Kernel adapter |
| Providing the actual blocking/polling closure body | Caller of `sys_wait` (kernel-side code that wraps xv6's `wait`) |
| Calling the closure exactly once and returning `i32` | **Generated Rust function (`sys_wait`)** |

## 8. Edge cases to verify

| # | Case | Expected behavior |
|---|------|-------------------|
| 1 | `wait` returns `0` (success, child pid encoded) | `sys_wait` returns `0` |
| 2 | `wait` returns `-1` (no children) | `sys_wait` returns `-1` |
| 3 | `wait` returns a negative PID | `sys_wait` returns that negative value unchanged |
| 4 | `wait` panics | Panic propagates; `sys_wait` must not catch or suppress it |
| 5 | Called from a context with no children | Depends entirely on what the supplied `wait` closure does; `sys_wait` itself adds no check |

## 9. Typed skeleton

```rust
/// xv6 `wait` syscall entry point.
///
/// Calls `wait` exactly once and returns its `i32` result unmodified.
///
/// # Arguments
/// * `wait` - A closure that blocks until a child process exits
///            and returns the child's exit status (>= 0) or -1.
///
/// # Returns
/// The exact `i32` value produced by calling `wait`.
pub fn sys_wait(wait: impl FnOnce() -> i32) -> i32 {
    // STEP 1: Call the closure exactly once.
    // STEP 2: Return the result unmodified.
    //
    // IMPLEMENTATION OMITTED — see second pass.
    todo!()
}
```

---

**Instructions for second pass**: Replace `todo!()` with the two-line body: call `wait()`, bind the result, return it. No other logic is required.
