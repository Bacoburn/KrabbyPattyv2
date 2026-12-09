# C-to-Rust Translation Brief: `acquire`

## 1. Overview and Responsibility Split

The C function `acquire` in xv6 implements a lock acquisition primitive that disables interrupts, checks ownership, spins on an atomic exchange, and executes a barrier.

**Responsibility Split:**
*   **Kernel Adapter (C caller):** Defines the actual atomic exchange logic (hardware instruction), the specific barrier implementation, the interrupt disabling mechanism, and the ownership check. It handles the panic on failure, records the CPU ID, and captures the caller's stack trace.
*   **Generated Function (Rust):** Pure control-flow orchestration. It enforces the ordering of operations (disable → check → spin → barrier) and manages the boolean state transitions. It must remain generic via function pointers/closures and contain no architecture-specific assembly or hardware intrinsics.

## 2. Control Flow Steps

1.  **Disable Interrupts:** Invoke `disable_interrupts` exactly once at the start. This must happen before any state inspection.
2.  **Ownership Check:** Invoke `holding` exactly once.
    *   If `true`: Return `false` immediately. Do **not** call `exchange` or `barrier`.
3.  **Acquisition Loop:** While `exchange` returns a non-zero value (indicating the lock is held), repeat.
    *   Treat the return value as an opaque integer; only zero signifies success/unlocked.
4.  **Barrier Execution:** Once `exchange` returns `0`, invoke `barrier` exactly once.
5.  **Success Return:** Return `true`.

## 3. Types, Signatures, and Integer Widths

| Entity | Rust Type / Signature | Notes |
| :--- | :--- | :--- |
| Return value | `bool` | Maps to C `int` where 0=false, 1=true. |
| `exchange` return | `u32` | Matches C atomic type width. Non-zero means locked. |
| `holding` return | `bool` | Direct mapping from C int predicate. |
| Callbacks | `impl FnOnce()` / `impl FnMut()` | See §4 for trait bounds. |
| Interrupts | No return type | Side-effect only. |
| Barrier | No return type | Side-effect only. |

### Exact Public Signature

```rust
pub fn acquire(
    disable_interrupts: impl FnOnce(),
    holding: impl FnOnce() -> bool,
    exchange: impl FnMut() -> u32,
    barrier: impl FnOnce(),
) -> bool
```

## 4. Bounds, Ownership, and Trait Selection

*   **`disable_interrupts: impl FnOnce()`**: Consumed after first call. Ensures it cannot be accidentally invoked again. Captures environment if needed but transfers no ownership out.
*   **`holding: impl FnOnce() -> bool`**: Consumed after single check. Cannot be reused; this statically guarantees the "check exactly once" contract.
*   **`exchange: impl FnMut() -> u32`**: Requires mutable access for each loop iteration. Must be `FnMut`, not `FnOnce`, because it is called repeatedly until success. Does not transfer ownership.
*   **`barrier: impl FnOnce()`**: Consumed after single invocation upon successful acquisition.
*   **No `'a` lifetimes**: All closures are passed by value and fully consumed/borrowed within the function scope. No references escape.

## 5. C Behavior Preservation Requirements

1.  **Interrupts disabled before any check**: The C version disables interrupts as the very first statement. Do not reorder.
2.  **No retry on holding=true**: If the lock is already held, return immediately. There is no spinning when `holding()` is true.
3.  **Spin loop condition**: Strictly `exchange() != 0`. No timeout, no backoff, no yield. This is a busy-wait.
4.  **Barrier after release**: The barrier fires *after* the exchange succeeds, not before.
5.  **Return semantics**: `false` = already held (caller panics). `true` = acquired.

## 6. Edge Cases to Verify

*   `holding` returns `true` on first call → must return `false` without calling `exchange`.
*   `exchange` returns `0` on first call → must skip loop entirely, call barrier once, return `true`.
*   `exchange` returns non-zero N times then `0` → must spin exactly N+1 times total.
*   `exchange` never returns `0` → infinite spin (expected; no timeout per spec).
*   Reentrancy: The function itself is safe to call from multiple threads/processes since all state is abstracted behind callbacks. The generated function holds no static/global state.
*   Panic safety: If `exchange` panics mid-loop, interrupts remain disabled (caller responsibility to handle via adapter wrapper). The generated function does not catch panics.

## 7. Typed Skeleton for Second Pass

```rust
/// Acquires a lock following the xv6 acquire protocol.
///
/// # Protocol
/// 1. Disable interrupts
/// 2. Check if already held; if so, return false (no exchange/barrier)
/// 3. Spin on exchange until it yields 0
/// 4. Execute barrier once
/// 5. Return true
///
/// # Safety / Invariants
/// - `holding` is called exactly once.
/// - `exchange` is called ≥1 time; called until it returns 0.
/// - `barrier` is called exactly once and only on success path.
/// - No reordering of interrupt disable relative to holding check.
pub fn acquire(
    disable_interrupts: impl FnOnce(),
    holding: impl FnOnce() -> bool,
    exchange: impl FnMut() -> u32,
    barrier: impl FnOnce(),
) -> bool {
    // STEP 1: Disable interrupts (must be first)
    // TODO: call disable_interrupts()

    // STEP 2: Ownership check (exactly once, early return)
    // TODO: if holding() { return false; }

    // STEP 3: Spin loop on exchange until 0
    // TODO: loop { if exchange() == 0 { break; } }

    // STEP 4: Barrier (exactly once, after acquisition)
    // TODO: call barrier()

    // STEP 5: Success
    // TODO: return true;
}
```
