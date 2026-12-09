# Translation Brief: `idtinit`

## 1. Function Signature

```rust
pub fn idtinit(base: u32, size: u32) -> [u8; 6];
```

No panics, no side effects, no I/O. Total function.

## 2. C Behavior Being Preserved

The C xv6 kernel computes `size - 1` as a **32-bit** unsigned value (`uint limit = size - 1`), loads the low 16 bits of that value plus the full 32-bit `base` into an `idt_pseudo_desc_attr` packed struct, and passes it to `lidt`. We reproduce the same byte layout the x86 `LIDT` instruction reads from memory.

## 3. Control-Flow Steps (all in the generated function)

| Step | Description |
|------|-------------|
| S1 | Compute `limit: u16` as `(size.wrapping_sub(1)) as u16` — the C code uses a `uint` (32-bit) subtraction; the low 16 bits are what the hardware reads. |
| S2 | Place `limit` into a `[u8; 6]` buffer as two little-endian bytes at indices `[0..2]`. |
| S3 | Place `base` into the same buffer as four little-endian bytes at indices `[2..6]`. |
| S4 | Return the buffer. |

## 4. Integer Width & Bounds Rules

- Both parameters are `u32`. No validation or clamping.
- `size` is **not** guaranteed non-zero. When `size == 0`, `size.wrapping_sub(1)` yields `0xFFFF_FFFF`, and truncation to `u16` yields `0xFFFF`. This matches C unsigned wraparound behavior and is correct (xv6 never calls with 0 but we must not panic).
- The `as u16` cast is a truncating cast; document that this is intentional.

## 5. Ownership & Safety

- Pure value semantics: no references, no raw pointers, no unsafe needed inside the function.
- The **caller** (kernel adapter layer) is responsible for writing the returned bytes into memory and executing `lidt`. That responsibility is explicitly *outside* this function.

## 6. Edge Cases to Verify

| Case | `size` | Expected `limit` (u16 LE) | Note |
|------|--------|---------------------------|------|
| Normal IDT | 256 | `[0xFF, 0x00]` | `255` fits in u16 |
| Zero | 0 | `[0xFF, 0xFF]` | wrapping → `0xFFFF_FFFF` → trunc `0xFFFF` |
| Max u32 | `u32::MAX` | `[0xFF, 0xFF]` | wrapping → `0xFF_FFFF_FFFF` → trunc `0xFFFF` |
| 65536 | 65536 | `[0x00, 0x00]` | `65535` fits u16; high byte is 0 |

Also verify `base` encoding independently: `base = 0xDEAD_BEEF` → bytes `[0xEF, 0xBE, 0xAD, 0xDE]` in indices `[2..6]`.

## 7. Typed Skeleton

```rust
/// Builds the 6-byte IDTR descriptor (2-byte limit + 4-byte base,
/// both little-endian) for loading via `lidt`.
///
/// # C equivalent
/// ```c
/// uint limit = size - 1;  // unsigned 32-bit wraparound
/// struct desc limit_base = { (uint16)limit, base, 0 };
/// lidt(&limit_base);
/// ```
pub fn idtinit(base: u32, size: u32) -> [u8; 6] {
    // S1: compute the truncated limit
    let limit: u16 = /* BODY — second pass */;

    // S2: encode limit LE into bytes [0..2]
    let mut buf = [0u8; 6];
    /* BODY — second pass */

    // S3: encode base LE into bytes [2..6]
    /* BODY — second pass */

    // S4: return
    buf
}
```

## 8. What the Kernel Adapter Handles (not this function)

- Allocating/locating the IDT table in physical memory.
- Writing the returned `[u8; 6]` into a descriptor structure in kernel `.data` / `.bss`.
- Executing the `lidt` instruction (requires `unsafe` + inline asm in the adapter layer).
- Setting up IDT gate entries themselves (trap gates for vectors 0–31, etc.).
