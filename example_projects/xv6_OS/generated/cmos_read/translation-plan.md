# Translation Brief: `cmos_read`

## 1. C Source (Reference)

The xv6 C original:

```c
int cmos_read(int reg){
  outb(0x702, reg);
  int timer = inb(0x704);
  return timer;
}
```

*(Exact port addresses may vary by platform; treat them as opaque constants passed via function pointers.)*

## 2. Control-Flow Steps

1. **Write register selector to port 0x702** — call `input`-side effect that writes the low byte of `register` to the address port. In the contract, this is performed by the **generated function** calling an adapter-provided callback or direct port-write.
2. **Delay 200 µs** — call the `delay` callback with value `200`. The generated function owns this call.
3. **Read data from port 0x704** — call `input` callback with the address `0x704`. The callback returns a `u8`. The generated function owns this call.
4. **Return value** — widen the `u8` to `u32` (zero-extend, no sign extension) and return it. The generated function owns this step.

## 3. Ownership of Responsibilities

| Responsibility | Owner |
|---|---|
| Actual port I/O instructions (`outb`, `inb`) | Kernel adapter (provided as callbacks) |
| Timing / delay semantics | Kernel adapter (provided as `delay` callback) |
| Ordering of write → delay → read | **Generated function** |
| Value of `register` parameter masking to low byte | **Generated function** |
| Zero-extension of `u8` → `u32` return | **Generated function** |
| Calling `out` callback exactly once | **Generated function** |
| Calling `delay` callback exactly once | **Generated function** |
| Calling `input` callback exactly once | **Generated function** |

## 4. Exact Signature and Integer Widths

```rust
pub fn cmos_read(
    register: u32,          // only low 8 bits are meaningful; mask to u8 internally
    out:        impl FnOnce(u16, u8),   // (port, value) — write side-effect
    delay:      impl FnOnce(i32),         // delay duration in µs
    input:      impl FnOnce(u16) -> u8,  // (port) -> byte read
) -> u32
```

- `register` is `u32` in the C `int` sense but only the low byte matters.
- `out` takes port as `u16`, value as `u8`.
- `input` takes port as `u16`, returns `u8`.
- Return type is `u32` (zero-extended from `u8`).

## 5. Bounds and Masking Rules

- The generated function must mask `register` to `& 0xFF` (or equivalently cast to `u8`) before passing it to the `out` callback. This preserves C behavior where `outb` only uses the low byte.
- The `u8` returned by `input` must be zero-extended to `u32`. Do **not** sign-extend (C `unsigned char` → `int` is zero-extension).

## 6. Edge Cases to Verify

| # | Case | Expected behavior |
|---|---|---|
| 1 | `register` = 0x1FF (all high bits set) | Only 0xFF passed to `out` callback |
| 2 | `register` = 0x00 | 0x00 passed to `out` |
| 3 | `input` returns 0x80 (high bit set) | Returns 0x00000080_u32, not 0xFFFFFFFF |
| 4 | `input` returns 0x00 | Returns 0x00000000_u32 |
| 5 | Callback call ordering | `out` called once, then `delay` called once with 200, then `input` called once — strict sequence |

## 7. Typed Skeleton

```rust
/// Reads a CMOS register by writing the selector to the address port,
/// waiting for the hardware to latch, then reading the data port.
///
/// # Contract
/// - `out` is called exactly once: (0x702, (register & 0xFF) as u8)
/// - `delay` is called exactly once: (200)
/// - `input` is called exactly once: (0x704)
/// - Returns the byte from `input` zero-extended to u32.
///
/// Port constants 0x702 / 0x704 are the standard ISA CMOS address/data ports.
pub fn cmos_read(
    register: u32,
    out: impl FnOnce(u16, u8),
    delay: impl FnOnce(i32),
    input: impl FnOnce(u16) -> u8,
) -> u32 {
    // Step 1: Write the register selector (low byte only) to port 0x702
    // out(0x702, (register & 0xFF) as u8)
    //
    // TODO: implement

    // Step 2: Delay for hardware to latch
    // delay(200)
    //
    // TODO: implement

    // Step 3: Read the data byte from port 0x704
    // let byte: u8 = input(0x704)
    //
    // TODO: implement

    // Step 4: Zero-extend and return
    // byte as u32
    //
    // TODO: implement

    unimplemented!()
}
```

## 8. Summary of Invariants for Second Pass

1. Three callbacks, each called **exactly once**.
2. Call order is fixed: `out` → `delay` → `input`.
3. Port address constants are `0x702` and `0x704` (as `u16`).
4. Delay argument is the constant `200` (as `i32`).
5. Mask `register` to `& 0xFF` before passing to `out`.
6. Return type is `u32`; conversion from `u8` is a zero-extension (`as u32` in Rust is sufficient and correct for unsigned types).
