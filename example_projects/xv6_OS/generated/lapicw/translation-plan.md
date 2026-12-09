# Translation Brief: `lapicw`

## 1. Original C Behavior

The xv6 C source is approximately:

```c
void lapicw(int index, int value) {
    *(volatile uint*)0xFFFFFFF0 = index;  // MMIO write (implicit in adapter)
    *(volatile uint*)0xFFFFFFF0;           // dummy read to flush posted write
}
```

Key C semantics: the MMIO write is *posted* (may be buffered); a subsequent read from the same address forces the write to commit before the function returns.

## 2. Responsibility Split

| Layer | Responsibility |
|-------|---------------|
| **Kernel adapter** (caller) | Supplies the volatile MMIO base address; wraps raw pointer dereference into the `write` and `read` closures; guarantees the address argument is the LAPIC MMIO offset `0x10` (or equivalent) for data register writes. |
| **`lapicw` function** | Receives the logical `index` and `value`, calls `write` exactly once, calls `read` exactly once (argument `8`) to flush, and discards the read result. Performs no address arithmetic. |

## 3. Control-Flow Steps

1. Call `write(index, value)` — exactly once, with the supplied arguments unchanged.
2. Call `read(8)` — exactly once. The argument `8` is the data-register offset within the LAPIC MMIO region (word index 8 relative to the base supplied by the adapter; adjust if the adapter convention differs — see §5).
3. Discard the return value of `read`.
4. Return `()`.

No branching, no loops, no error handling.

## 4. Signature and Integer Widths

```rust
pub fn lapicw(
    index: u32,
    value: u32,
    write: impl FnOnce(u32, u32),
    read: impl FnOnce(u32) -> u32,
)
```

| Parameter | Type | Notes |
|-----------|------|-------|
| `index` | `u32` | Already a word index (not a byte address). The adapter converts to byte address before the volatile write. |
| `value` | `u32` | Payload to write. |
| `write` | `impl FnOnce(u32, u32)` | Performs the volatile MMIO store; receives `(index, value)`. |
| `read` | `impl FnOnce(u32) -> u32` | Performs the volatile MMIO load; receives the register offset to read; result is discarded. |

All integer types are `u32` (unsigned, 32-bit). No signed arithmetic. No overflow concerns: the function performs no arithmetic at all.

## 5. Edge Cases to Verify

| Case | Expected behavior |
|------|-------------------|
| `index = 0` | Written as-is; no special-casing. |
| `index = u32::MAX` | Written as-is; no wrapping or sign extension. |
| `value = 0` | Still performs the write and flush read. |
| `read` returning any value | Silently discarded; no panic, no assert. |
| Closure call count | Each closure must be called exactly once (enforced by `FnOnce`). |
| No re-entrancy | Function is not re-entrant; caller must provide mutual exclusion if needed (same as C). |

## 6. Typed Skeleton

```rust
/// Translate of xv6 `lapicw`.
///
/// # Safety contract (enforced by types, not unsafe)
/// - `write` and `read` must perform the actual volatile MMIO access.
/// - The adapter supplies the correct base-address arithmetic.
///
/// # C semantics preserved
/// - Posted write is flushed by a subsequent read before returning.
pub fn lapicw(
    index: u32,
    value: u32,
    write: impl FnOnce(u32, u32),
    read: impl FnOnce(u32) -> u32,
) {
    // Step 1: Perform the MMIO register write.
    // (body left for second pass)
    todo!()
}
```

## 7. What NOT to Do in This Function

- Do not add `unsafe` — all pointer work is in the adapter closures.
- Do not interpret `index` as a byte address.
- Do not check or bound `index` (C does not).
- Do not use the return value of `read`.
- Do not loop or retry (C does not).
