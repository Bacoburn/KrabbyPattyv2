# Translation Brief: `ioapicread` (x86 xv6 Kernel)

## 1. Purpose

Perform an atomic I/O APIC register read: select the target register by writing its index to the IOMMR memory-mapped register, then read the resulting data from the IORDATA register. The C caller supplies volatile MMIO access through closures; the generated Rust function provides the sequencing logic.

---

## 2. Control-Flow Steps

| # | Action | Notes |
|---|--------|-------|
| 1 | Invoke `select(register)` exactly once | Writes the register index to IOMMR. |
| 2 | Invoke `read_data()` exactly once | Reads the data register (IORDATA). |
| 3 | Return the u32 value unchanged | Every bit passes through; no masking, sign-extension, or transformation. |

The two side-effecting closures are called in strict sequence. Step 1 must complete before step 2 begins (single-threaded, no reordering possible in safe Rust).

---

## 3. Type Signatures & Integer Widths

```rust
pub fn ioapicread(
    register: u32,
    select: impl FnOnce(u32),
    read_data: impl FnOnce() -> u32,
) -> u32
```

- **`register`**: `u32` — the I/O APIC register index (e.g., `IOAPIC_IOWR` 0x00, or data registers 0x10–0x3F). Passed unchanged to `select`.
- **`select`**: `impl FnOnce(u32)` — consumes a `u32` (the register index). In the kernel adapter this closure performs the volatile store to the IOMMR MMIO address.
- **`read_data`**: `impl FnOnce() -> u32` — takes no arguments, returns a `u32`. In the kernel adapter this closure performs the volatile load from the IORDATA MMIO address.
- **Return**: `u32` — the raw register value.

All integer types are `u32` (unsigned, 32-bit, no sign extension). No intermediate widening or narrowing occurs.

---

## 4. Ownership & Closure Semantics

| Concern | Rule |
|---------|------|
| Closure call count | `FnOnce` guarantees exactly one call; the type system enforces this. |
| Capture | Closures may capture environment (MMIO base address, pointer). Rust drop semantics handle cleanup after the single call. |
| No aliasing concern | `FnOnce` prevents the closure from being called twice or stored, matching the C imperative sequence. |
| Move semantics | Closures are consumed (moved into `ioapicread`); caller loses ownership after the call. |

---

## 5. C Behavior to Preserve

The original xv6 C code (e.g., in `lapic.c` / `ioapic.c`):

```c
static uint32_t ioapicread(int reg) {
  ioapic->iommr = reg;   // volatile store
  return ioapic->iodata;  // volatile load
}
```

Properties preserved:
- **Strict ordering**: the store to IOMMR happens-before the load from IORDATA (enforced by program order in both C and Rust).
- **No reordering by compiler**: the C compiler cannot reorder the two volatile accesses. In Rust the closures are opaque `FnOnce` calls, which the compiler cannot reorder across.
- **No hardware reordering concern**: the x86 memory model treats MMIO accesses to device memory as uncached/strongly-ordered with respect to each other when issued from the same thread.

---

## 6. Edge Cases to Verify

| Case | Expectation |
|------|-------------|
| `register == 0` (IOAPIC_IOWR) | Select succeeds; data reflects selection register if read back. |
| `register` in data range (0x10–0x3F) | Correct redirected register value returned. |
| `register` has bits above 8 set | Passes through to `select` unchanged; hardware behavior is platform-defined but the function must not truncate. |
| `read_data` returns 0x0000_0000 | Returned as-is. |
| `read_data` returns 0xFFFF_FFFF | Returned as-is. |
| All 32 bits significant | No masking occurs. |

---

## 7. Kernel Adapter Responsibilities (outside this function)

| Responsibility | Where |
|----------------|-------|
| Providing the IOMMR volatile write | `select` closure body |
| Providing the IORDATA volatile read | `read_data` closure body |
| Ensuring MMIO base address is correct | Captured in closures |
| Memory ordering fences (if needed for I/O APIC spec) | Inside closures if hardware requires it; typically not on x86 for uncached MMIO |

The generated function itself contains **no** unsafe code, **no** pointer arithmetic, and **no** volatile operations. Those are encapsulated by the caller-supplied closures.

---

## 8. Typed Skeleton

```rust
/// Read a single register from the I/O APIC.
///
/// # Contract
/// - `select` is called exactly once with `register` as its argument.
/// - `read_data` is called exactly once after `select` returns.
/// - The returned `u32` is the unmodified value produced by `read_data`.
///
/// # Arguments
/// * `register`  — The I/O APIC register index to read.
/// * `select`    — Closure that writes the register index to the IOMMR MMIO register.
/// * `read_data` — Closure that reads the IORDATA MMIO register and returns its value.
pub fn ioapicread(
    register: u32,
    select: impl FnOnce(u32),
    read_data: impl FnOnce() -> u32,
) -> u32 {
    // Step 1: select the target register
    todo!()

    // Step 2: read the data register
    todo!()

    // Step 3: return the value unchanged
    todo!()
}
```

---

## 9. Invariants for the Second Pass

1. The body must consist of exactly three logical steps (select, read, return) in that order.
2. No transformation of `register` before passing to `select`.
3. No transformation of the value returned by `read_data`.
4. No loops, no conditionals, no recursion.
5. No `unsafe` block inside this function.
6. The function is `pub` (visible to the kernel crate).
