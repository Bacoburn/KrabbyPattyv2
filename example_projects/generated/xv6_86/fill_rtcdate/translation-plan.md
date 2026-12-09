# Translation Brief: `fill_rtcdate`

## Overview

Translate the xv6 `fill_rtcdate` C function from reading CMOS RTC registers into an idiomatic Rust function that accepts a portable read callback, performing no BCD decoding.

## Reference C Source

```c
// xv6 kernel: proc.c or time-related file
void
fill_rtcdate(uint8_t *buf)
{
  for(int i = 0; i < 6; i++) {
    buf[i] = cmos_read(RTC_*); // varies per register
  }
}
```

In xv6 the actual implementation issues six individual `cmos_read` calls to registers at ports `0x00` (seconds), `0x02` (minutes), `0x04` (hours), `0x07` (day), `0x08` (month), `0x09` (year), storing each raw byte into `buf[0..6]`.

---

## Numbered Translation Brief

### 1. Function signature

```rust
pub fn fill_rtcdate(read: impl FnMut(u32) -> u32) -> [u32; 6]
```

| Parameter | Type | Role |
|-----------|------|------|
| `read` | `impl FnMut(u32) -> u32` | Abstracts CMOS register read; kernel adapter supplies port-I/O logic |
| Return | `[u32; 6]` | Raw register values in fixed order |

**Integer widths**: The C function uses `uint8_t` buffer values (0–255). The Rust signature widens to `u32` to avoid the caller needing a cast and to match xv6's `cmos_read` return type (which returns `uint32`-wide register contents). No truncation occurs here; any masking is the kernel adapter's responsibility.

---

### 2. Register addresses and order

| Index | CMOS register | RTC field | Address constant |
|-------|--------------|-----------|-----------------|
| 0 | Register C | seconds | `0x00` |
| 1 | Register B | minutes | `0x02` |
| 2 | Register C | hours | `0x04` |
| 3 | Register C | day | `0x07` |
| 4 | Register C | month | `0x08` |
| 5 | Register C | year | `0x09` |

Each address is passed to `read` exactly once. The order is fixed and must match the table above.

---

### 3. Control-flow steps

1. **Define the register address table** as a `[u32; 6]` const array.
2. **Call `read`** six times, indexing `read(REGISTER_ADDRESSES[i])`, storing results in a mutable `[u32; 6]` accumulator.
3. **Return** the accumulator array by value (move semantics; no heap allocation).

There are no branches, loops with early exit, or error conditions. The C function is straight-line code.

---

### 4. Bounds and ownership rules

- **No bounds checking needed**: all addresses are compile-time constants; no user-supplied index.
- **No ownership transfer from caller**: `read` is consumed by value (`impl FnMut`), so it cannot be used after the call. This mirrors the C function's fire-and-forget side effects.
- **Return value ownership**: The caller owns the `[u32; 6]` array. It is stack-allocated; no lifetime parameters are needed.
- **No aliasing concerns**: The array is locally constructed and returned; no shared references exist.

---

### 5. C behavior to preserve

| C behavior | Rust guarantee |
|------------|---------------|
| Registers are read in a fixed, specific order | Same order enforced by const table iteration |
| Raw (undecoded) register bytes are stored | No BCD-to-binary conversion performed |
| Each register read exactly once | No retry, no redundant reads |
| No error checking on read results | Same: return whatever `read` provides |
| xv6 masks to 8 bits inside `cmos_read` | **Kernel adapter's responsibility** to mask if needed; this function does not mask |

---

### 6. Responsibility split

| Responsibility | Owner |
|----------------|-------|
| Issuing actual port I/O (`outb`/`inb` to RTC ports 0x70/0x71) | **Kernel adapter** (supplied closure) |
| Masking to 8 bits if hardware returns >255 | **Kernel adapter** |
| Ensuring the six reads happen in address order | **This function** |
| Storing results into the fixed-size return array | **This function** |
| BCD decoding (if the caller needs it) | **Neither** — deferred to a later layer |
| Handling RTC-not-ready or NMI races | **Kernel adapter** (outside scope) |

---

### 7. Edge cases to check

1. **Read returning values > 255**: The function must faithfully return whatever `read` provides. If the adapter doesn't mask, wide values propagate. This is intentional—the function does not filter.
2. **Register ordering regression**: Verify that index 0 maps to address `0x00`, index 5 maps to `0x09`, and that addresses `0x01`, `0x03`, `0x05`, `0x06` are **never** read.
3. **No short-circuit / lazy evaluation**: All six reads must occur unconditionally. A simple loop or array construction guarantees this.
4. **Reentrancy**: The function is `pub` and may be called from any context. It has no shared state, so it is trivially thread-safe given that `read` is by-value.
5. **Panic safety**: No panics are possible in the function body itself. If `read` panics, the stack is unwound normally.

---

### 8. Typed skeleton (body left for second pass)

```rust
/// CMOS RTC register addresses in read order:
/// sec, min, hour, day, month, year.
const RTC_REG_ADDRS: [u32; 6] = [0x00, 0x02, 0x04, 0x07, 0x08, 0x09];

/// Read six RTC registers via the provided closure and return raw values.
///
/// # Arguments
/// * `read` — callable that maps a register address to its raw byte value.
///
/// # Returns
/// A fixed-size array `[second, minute, hour, day, month, year]`.
/// Values are **not** BCD-decoded; see `rtcdate_to_unix` for conversion.
pub fn fill_rtcdate(read: impl FnMut(u32) -> u32) -> [u32; 6] {
    // --- body to be implemented in second pass ---
    unimplemented!()
}
```

---

## End of brief

This brief is self-contained. In the second request, supply it alongside any additional constraints (e.g., `no_std`, specific xv6 port addresses) and request the completed body for `fill_rtcdate`.
