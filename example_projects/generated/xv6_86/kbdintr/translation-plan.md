# Translation Brief: `kbdintr`

## 1. C Source Reference

```c
void kbdintr(void) {
  consintr();
}
```

The C function takes no arguments and returns nothing. It performs a single operation: calls the console interrupt handler `consintr()`, which drains the keyboard device by reading scan codes from port 0x60 and enqueuing them into the console input buffer.

## 2. Control-Flow Steps

1. Receive the opaque reader token `getter: T` from the caller (kernel adapter provides this).
2. Invoke `dispatch` exactly once, passing `getter` through unchanged.
3. Return.

No loops, no branches, no early exits.

## 3. Rust Signature and Types

```rust
pub fn kbdintr<T>(getter: T, dispatch: impl FnOnce(T));
```

| Parameter  | Type                        | Ownership                              |
|------------|-----------------------------|----------------------------------------|
| `getter`   | `T` (generic, user-chosen)  | Consumed — moved into `dispatch`       |
| `dispatch` | `impl FnOnce(T)`            | Consumed — called exactly once          |

Return type: `()` (unit). No integer widths are involved; the function is parameterized over an opaque token type.

## 4. Bounds and Ownership Rules

- `T` is entirely unconstrained (no `Send`, `Sync`, `Copy`, or trait bounds). The generated function must not require any bounds beyond what the signature already provides.
- `getter` is moved into `dispatch` by value. There is no way for the caller to recover it after the call.
- `dispatch` is `FnOnce`, so it may consume `T`. The function must call it exactly once — zero calls would violate the contract of delivering the event, two calls would be a logic error.

## 5. C Behavior to Preserve

- **Idempotence at the device level**: C calls `consintr()` which reads the 8042 data register repeatedly until the "ready" bit clears. The Rust translation does not need to model device I/O — `dispatch` encapsulates that side effect. The translated function only guarantees the dispatch call happens.
- **No return value**: Both C and Rust return unit.
- **No error path**: C has no error handling here. The Rust signature likewise has no `Result`.

## 6. Edge Cases to Verify

- If `T` is `!Send` or `!Sync`, the function must still compile and work correctly (no hidden bounds).
- If `T` is `ZST` (zero-sized), dispatch must still be called once.
- The function must not introduce any implicit cloning of `T`.
- No panics in the generated code path itself (panic safety: the body should be panic-free if `dispatch` is).

## 7. Division of Responsibility

| Concern                          | Handled by                                      |
|----------------------------------|---------------------------------------------------|
| Hardware port I/O (0x60 reads)   | `dispatch` closure (kernel adapter provides it)   |
| Scancode translation / buffering  | `dispatch` closure (via `consintr` equivalent)    |
| Guaranteeing dispatch is invoked  | Generated `kbdintr` function                      |
| Providing the `T` token           | Kernel adapter at the call site                    |
| Type-safety of token flow         | Generated function signature                        |

## 8. Typed Skeleton (second pass fills body)

```rust
/// Translated from C `kbdintr(void) { consintr(); }`.
///
/// Calls `dispatch` exactly once with the reader token `getter`.
pub fn kbdintr<T>(getter: T, dispatch: impl FnOnce(T)) {
    // BODY: invoke dispatch once with getter.
    // No other operations are permitted.
    unimplemented!()
}
```
