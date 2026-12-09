# Translation Brief: `sys_getpid`

## Function Signature

```rust
pub fn sys_getpid(read_pid: impl FnOnce() -> i32) -> i32
```

- **Input:** One closure `read_pid` of type `impl FnOnce() -> i32`. It takes no arguments and returns an `i32`.
- **Output:** An `i32` — the PID value, passed through from the closure unchanged.
- **Integer widths:** The PID is an `i32` (signed 32-bit), matching the C convention where `pid_t` is `int`.

## Control-Flow Steps

1. Invoke `read_pid` exactly once.
2. Return its result unchanged.

## C Behavior to Preserve

The C kernel implementation of `sys_getpid` is:

```c
int sys_getpid(void) {
    return myproc()->pid;
}
```

The closure `read_pid` encapsulates the responsibility of locating the current process and reading its `pid` field. The translated function itself only guarantees that the closure is called exactly once and the result is returned as-is.

## Ownership and Bounds Rules

- `read_pid` is `FnOnce`: it may be called exactly once. There is no requirement to call it more than once, and calling it more than once would be a logic error at the caller level.
- No bounds checking is performed on the returned PID. The C kernel does not validate the PID either; it trusts that `myproc()` returns a valid process structure. The same trust assumption carries over.
- No allocation, no side effects beyond what the closure performs.

## Responsibilities Split

| Responsibility | Handled by |
|---|---|
| Calling the closure to obtain the raw PID | This generated function |
| Providing a closure that reads `myproc()->pid` | Kernel adapter (caller) |
| Ensuring `myproc()` returns a valid proc structure | Kernel adapter / xv6 scheduler |

## Edge Cases to Verify

- **PID value zero:** The xv6 kernel assigns the idle process PID 1, so PID 0 should never appear in practice, but the function does not filter it — pass-through is correct.
- **Single invocation guarantee:** Confirm the closure is not called zero times (the function must always return a PID) and not called more than once.
- **No error path:** The C function has no error return. The Rust signature mirrors this: no `Result`, no `Option`.

## Typed Skeleton

```rust
/// Returns the PID of the calling process.
///
/// The caller supplies `read_pid`, a closure that reads the current
/// process's PID from kernel state. This function calls it exactly
/// once and returns the value unchanged.
pub fn sys_getpid(read_pid: impl FnOnce() -> i32) -> i32 {
    // Step 1: invoke read_pid once
    let pid: i32 = /* TODO */;

    // Step 2: return it unchanged
    /* TODO */
}
```
