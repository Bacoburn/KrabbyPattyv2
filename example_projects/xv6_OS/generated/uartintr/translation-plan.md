# Translation Brief: `artintr`

## 1. Purpose

Translate the xv6 `artintr` function (8250 UART interrupt handler) into a safe, generic Rust entry point. The C version reads the interrupt ID register, acknowledges the appropriate interrupt source, and drains the receive buffer. The Rust version separates the hardware-read and hardware-drain responsibilities from the caller's dispatch logic.

## 2. C behavior to preserve

The C `artintr()` in `uart.c` performs these steps in order:

1. Read the IIR (Interrupt Identification Register) from the UART's base I/O port offset 2 (the "modem status / IIR" port).
4. Match the top bits of IIR against the known interrupt sources (LSR, MSI, RX, timeout).
5. Acknowledge / drain the corresponding source (typically read the RBR register in a loop until no more data, or read the LSR to clear errors).

In xv6 this function is called from the trap/dispatch path when an IRQ for COM1 fires. It is responsible for keeping the receive ring buffer fed and preventing interrupt storms.

## 3. Typed skeleton

```rust
/// Entry point for the UART interrupt handler.
///
/// `getter`   – the serial reader token (e.g. a struct wrapping the I/O base
///              port). This is passed back to `dispatch` so the caller can
///              read the IIR, ack the source, and drain the FIFO.
/// `dispatch` – a once-callable closure that performs the actual hardware
///              interaction using the token.
///
/// # Guarantees
/// * `dispatch` is called exactly once.
/// * The token handed to `dispatch` is the same value supplied as `getter`.
/// * No allocation occurs on the happy path.
///
/// # Edge cases the second pass must verify
/// * If `dispatch` panics, the handler must not leave the UART in a state
///   that prevents future interrupts (i.e. the interrupt controller's
///   in-service bit is cleared by the caller/trap path, not here).
/// * Integer widths: IIR is an 8-bit value; reads must use `u8`, not `u32`.
/// * The function must be `no_mangle`-compatible if linked into a kernel
///   vector table (caller's concern; the signature itself is generic so
///   extern linkage is added at the call-site boundary).
pub fn uartintr<T>(getter: T, dispatch: impl FnOnce(T)) {
    // ── Step 1: Consume the token ──────────────────────────────────────
    // Call dispatch exactly once with `getter`.
    // Do NOT clone or drop `getter` beforehand.
    // The body is intentionally left for the second pass.
    todo!()
}
```

## 4. Detailed rules for the second pass

| # | Rule | Rationale |
|---|------|-----------|
| 1 | Call `dispatch(getter)` exactly once. | The C handler is invoked once per IRQ; the closure encapsulates all hardware reads. |
| 2 | Do **not** transform, wrap, or partially consume `getter`. Pass it by value. | Ownership transfer is the simplest contract; the caller decides the token's type `T`. |
| 3 | No bounds checking is needed inside this function itself; bounds checks on buffer writes belong to the downstream drain logic inside `dispatch`. | Separation of concerns: this function is a pure dispatch shim. |
| 4 | The function must be `#[inline]` or `#[inline(always)]` in the final kernel build. | Matches C's likely inlining of a small IRQ handler. |
| 5 | Return type is `()` — the hardware acknowledge is a side effect inside `dispatch`. | xv6's `artintr` returns void. |
| 6 | No `unsafe` inside this function. All unsafe I/O port reads live inside the closure provided by the caller. | Keeps the generic boundary safe. |
| 7 | The generic `T` must **not** require `Send`, `Sync`, `'static`, `Copy`, or `Clone`. | The kernel IRQ context is single-core (x86); no cross-thread constraints are needed. |
| 8 | If a `#[no_mangle] pub extern "C" fn artintr_c()` wrapper is needed for the IDT vector, that wrapper lives outside this function and calls `uartintr(token, |t| { ... })` with a concrete `T`. | The generic function stays pure; the extern shim is the kernel adapter. |

## 5. Edge cases to test in the second pass

1. **Spurious interrupt**: IIR returns 0x01 (no interrupt pending). The closure inside `dispatch` will detect this; the shim still calls `dispatch` once — it must not short-circuit.
2. **Interrupt storm**: The drain loop inside `dispatch` must terminate. The shim does not need to enforce this, but documentation should note it.
3. **Nested/NMI preemption**: On x86, IRQ handlers may be preempted by NMIs. The shim has no locks; correctness relies on the trap path masking the IRQ line before calling. This function must **not** add its own masking.
4. **Panic inside `dispatch`**: In a kernel context a panic is fatal or triggers a reboot. The shim does not need unwind safety, but if the kernel uses `panic_immediate_abort`, the todo!() placeholder will compile to `ud2` which is correct for an unreached branch.

## 6. Summary of responsibility split

| Responsibility | Belongs to |
|---|---|
| Read IIR register (`inb`) | Closure inside `dispatch` (caller) |
| Read/clear LSR, drain RBR | Closure inside `dispatch` (caller) |
| Acknowledge interrupt at PIC/APIC (EOI) | Kernel trap dispatcher (outside this function) |
| Call `dispatch` exactly once with the original token | **This function (`uartintr`)** |
| Type erasure / monomorphization of `T` | Compiler (automatic) |
| Provide concrete `T` (e.g. `Uart0Port`) | Kernel adapter / call site |
