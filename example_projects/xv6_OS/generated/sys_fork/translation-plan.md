# Translation Brief: `sys_fork` (xv6 C → Rust)

---

## 1. Semantic Summary

The C xv6 `fork()` allocates a new process context (trapframe, pagetable, memory copy) and returns 0 to the child and the child's PID to the parent. In the Rust translation we **invert control**: the caller (or a test harness) supplies a closure `fork: impl FnOnce() -> i32` that performs the real xv6 fork machinery (written in C or simulated). The Rust wrapper simply invokes it exactly once and propagates the signed `i32` return value unchanged.

---

## 2. Exact Rust Signature

```rust
pub fn sys_fork(fork: impl FnOnce() -> i32) -> i32;
```

| Aspect              | Value                              |
|---------------------|-------------------------------------|
| Visibility          | `pub`                             |
| Name                | `sys_fork`                         |
| Argument            | `impl FnOnce() -> i32`             |
| Return type         | `i32` (signed 32-bit)              |
| Trait bounds        | None beyond `FnOnce`                |
| Generics            | One (anonymous via `impl`)          |

---

## 3. Integer Widths & Type Mapping

| xv6 C type          | C++ original  | Rust translation | Width |
|---------------------|---------------|------------------|-------|
| `int` (return)      | `int`         | `i32`            | 32-bit signed |

The C `fork()` in xv6 returns `int` (32-bit signed on x86). We use `i32` to match exactly. No widening, no narrowing—bit-for-bit identical.

---

## 4. Control-Flow Steps

1. **Receive closure** `fork`.
2. **Call** `fork()` exactly once.
3. **Return** the `i32` result verbatim.

No error handling, no panic, no retry, no additional branching. The function is a single-call trampoline.

---

## 5. Behavioral Contract

| Property | Rule |
|----------|------|
| **Call count** | `fork` must be called **exactly once**. Never zero times, never more than once. |
| **Return fidelity** | The `i32` returned by `fork` is the `i32` returned by `sys_fork`. No transformation, no overflow check, no clamping. |
| **Panics in closure** | If `fork` panics, the panic propagates unwinding. `sys_fork` does not catch it. The caller is responsible for any panic policy (xv6 typically uses `panic`/`halt`). |
| **Side effects** | `sys_fork` has no side effects of its own. All observable behavior comes from the closure. |
| **Reentrancy / ordering** | Not the responsibility of `sys_fork`—the kernel scheduler / lock ordering governs that externally. |

---

## 6. Ownership & Borrow Rules

| Item | Rule |
|------|------|
| `fork` closure | Moved into `sys_fork` (by value). `FnOnce` guarantees it can only be called once; the compiler enforces single-use. |
| Captured environment | Whatever the caller captures in the closure is the caller's responsibility (moved/borrowed at closure creation, not at call site). |
| Return value | A plain `i32`—no ownership concerns. |

No `unsafe`, no raw pointers, no lifetime parameters needed.

---

## 7. Edge Cases to Verify in Tests

| # | Case | Expected behavior |
|---|------|-------------------|
| 1 | `fork` returns `0` | `sys_fork` returns `0` |
| 2 | `fork` returns a positive PID (e.g., `1`) | Returned unchanged |
| 3 | `fork` returns `i32::MIN` | Returned unchanged |
| 4 | `fork` returns `i32::MAX` | Returned unchanged |
| 5 | `fork` returns `-1` (fork failure in xv6) | Returned unchanged |
| 6 | `fork` panics | Panic propagates; no catch |
| 7 | Closure called exactly once | Enforced by `FnOnce` at compile time |

---

## 8. Typed Skeleton (body left for second pass)

```rust
/// Rust translation of xv6 `sys_fork`.
///
/// # Contract
/// - Calls `fork` exactly once.
/// - Returns the closure's `i32` result verbatim.
/// - Panics in `fork` propagate.
pub fn sys_fork(fork: impl FnOnce() -> i32) -> i32 {
    // ---- second-pass implementation ----
    todo!("translate from xv6 fork() control flow")
}
```

---

## 9. Responsibility Split

| Concern | Owner |
|---------|-------|
| Actual process duplication (pagetable, trapframe, address space copy) | C xv6 kernel via the supplied closure |
| Invocation count guarantee (exactly once) | Rust compiler (`FnOnce`) |
| Signed 32-bit value preservation | Rust type system (`i32`) |
| Panic policy | Kernel / caller (not `sys_fork`) |
| Scheduler / lock ordering around fork | Kernel caller, outside `sys_fork` |

---

**End of brief. Proceed to second pass with the skeleton above to fill in the body.**
