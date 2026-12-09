**Translation Brief #1: `printint` (C-to-Rust Kernel Adapter)**

1. **Context & Purpose**  
   - Translate xv6’s `printint(int num, int base, int sign)` (C) to a Rust function for use in kernel-mode, with callback-based character emission (`emit`).
   - Preserve *exact* semantics: sign handling, i32::MIN correctly printed, base 10/16 support, no heap allocation, fixed-size stack buffer.

2. **C Behavior to Preserve**
   - `num`: signed `int` (32-bit two’s complement).
   - `base`: `10` or `16`; other bases undefined in xv6 → **only support `10` and `16`**, assert or panic on other values.
   - `sign`: non-zero ⇒ treat as signed; zero ⇒ treat `num` as unsigned (`u32`).
   - Output: ASCII digits `'0'`–`'9'`, `'a'`–`'f'` (lowercase), in most-significant-to-least-significant order.
   - Special cases:
     - `0` printed as `"0"` (not empty).
     - Negative signed value: emit `'-'` *before* digits (even for `i32::MIN`).
     - For unsigned, interpret `num` as `u32` (e.g., `-1` → `"ffffffff"`).
   - Emit each digit as its ASCII code (e.g., `'0'` = 0x30), as `i32`, via `emit`.

3. **Rust Signature**
   ```rust
   pub fn printint(
       value: i32,
       base: u32,
       signed: bool,
       mut emit: impl FnMut(i32),
   )
   ```
   - **Integer widths**: `i32`, `u32`, `u8` for digit lookup; *no `usize`*, *no allocation*.
   - **Ownership**: `emit` is mutable but not owned (caller manages closure state); `value` and `base` are consumed.

4. **Algorithm & Control Flow**
   1. **Preconditions**:  
      - Assert `base == 10 || base == 16`. (Kernel panic if violated.)
   2. **Handle sign (if `signed == true`)**:
      - If `value < 0`, set `negative = true`, convert to positive magnitude:
        - For `i32::MIN`, use `-(value as u32) as i32` (equivalently: `-(value as u32) as i32` overflows in Rust, so use `(value as u32) as i32` and negate as `u32`, then cast back — see below).
        - Safe approach: `let mut mag = (value as u32) as i32; if value < 0 { mag = -(value as u32) as i32; }`  
          ❗ *Cf. `i32::MIN`*: negation overflows → use `value.abs_safe()` or `value.wrapping_neg()` or compute magnitude via `-(value as u32) as i32`.
          → **Use**: `let mag = if value < 0 { -(value as u32) as i32 } else { value };`
          - `-(value as u32) as i32` is well-defined: `value = i32::MIN`, `value as u32 = 0x80000000`, negating as `u32` gives `0x80000000`, cast to `i32` = `i32::MIN` again (two’s complement bit pattern), but **we only need its unsigned value for division**.
          - Better: compute `mag_u32 = if value < 0 { -(value as u32) } else { value as u32 }`.
      - Emit `'-'` (`0x2D`) if `negative`.
   3. **Handle unsigned case** (`signed == false`):
      - `let mut mag_u32 = value as u32;`
   4. **Special zero case**:
      - If `mag_u32 == 0`, call `emit(b'0' as i32); return;`.
   5. **Digit extraction loop** (using `mag_u32`):
      - Use fixed-size `DIGITS` array: `[u8; 12]` (max digits: `log10(2^32) ≈ 9.6`, so 10 for base10, 8 for base16 → 12 is safe).
      - `let mut buf = [0u8; 12]; let mut i = buf.len();` (fill backwards).
      - Loop: while `mag_u32 > 0`:
        - `let digit = (mag_u32 % base) as u8;`
        - `buf[--i] = if digit < 10 { b'0' + digit } else { b'a' + (digit - 10) };`
        - `mag_u32 /= base;`
   6. **Emit digits**: from `buf[i..]` (in ascending index ⇒ most-to-least significant).
      - For each `byte` in slice, `emit(byte as i32);`

5. **Edge Cases & Checked Conditions**
   - ✅ `value == i32::MIN`, `signed = true`, `base = 10` → `"2147483648"` (with `-` prefix).
   - ✅ `value == -1`, `signed = false`, `base = 16` → `"ffffffff"`.
   - ✅ `value == 0`, any `base`, `signed` → `"0"`.
   - ✅ `base == 8` or `2` → **panic!** (not supported per spec).
   - ✅ No heap allocation: all on stack (`buf`), no `Box`/`String`.

6. **Responsibility Separation**
   - **Generated function (`printint`)**:
     - Parses input.
     - Computes magnitude (handling two’s complement safely).
     - Fills digit buffer.
     - Emits characters via `emit`.
   - **Kernel adapter (caller)**:
     - Provides `emit` closure that sends `i32` bytes to a console or buffer (e.g., UART or ring buffer).
     - Responsible for buffering/flushing; `printint` is side-effect-only.

7. **Typed Skeleton**
   ```rust
   pub fn printint(
       value: i32,
       base: u32,
       signed: bool,
       mut emit: impl FnMut(i32),
   ) {
       // Step 1: validate base
       // Step 2: compute magnitude as u32 (handling i32::MIN)
       // Step 3: emit '-' if negative signed
       // Step 4: handle zero
       // Step 5: digit extraction loop (fill buffer backwards)
       // Step 6: emit buffer contents
   }
   ```

**Next step**: In the second pass, implement the body inside the skeleton, using safe Rust operations, `assert`/`panic` for precondition failures, and verified digit emission.
