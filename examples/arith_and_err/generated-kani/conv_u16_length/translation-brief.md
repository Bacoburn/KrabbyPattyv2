## Rust interface

The crate must expose the following public function at the root level:

```rust
pub fn conv_u16_length(value: i32, mode: u8) -> Option<u16>
```

**Call Sites:**
*   `main` (in `src/main.rs`) must call `conv_u16_length`.
*   The verifier/Kani harness calls `conv_u16_length` directly across the full domain of `i32` and `u8`.

**Responsibility Split:**
*   **Parsing/Validation:** Handled entirely in `main` (argument count, syntactic validity, range checks on `-99..=99` for value and `0..=1` for mode).
*   **Computation/Guarding:** Handled inside `conv_u16_length`. It returns `None` if the preconditions from the contract are violated (value outside range or invalid mode), otherwise it computes the result.
*   **Output:** Handled in `main`. Maps `Some(u)` to printing the integer, `None` to printing "invalid conversion", and parse failures to printing "invalid".

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments: `VALUE` and `MODE`.
*   `VALUE`: Base-10 integer, optional leading sign (`+` or `-`), digits only. Range check in `main`: `-99..=99`.
*   `MODE`: Base-10 integer, optional leading sign, digits only. Range check in `main`: `0..=1`.
*   No trailing whitespace handling is required by the C source (`strtol` with `end == text || *end != '\0'`). The Rust equivalent must enforce no trailing characters.

**Exit Status & Output:**
*   **Success (Valid args, valid conversion):** Exit 0. Stdout: `<u16 value>\n`. Stderr: empty.
*   **Success (Valid args, invalid conversion per contract):** Exit 0. Stdout: `invalid conversion\n`. Stderr: empty.
*   **Failure (Invalid arg count or syntax):** Exit 0. Stdout: `invalid\n`. Stderr: empty.

**Contract-Specific Logic:**
*   If `conv_u16_length` receives a value outside `-99..=99` or mode not in `{0, 1}`, it returns `None`. In CLI context, this maps to "invalid conversion".
*   *Note:* The C code has undefined behavior for values that cause `abs()` overflow (e.g., `i32::MIN`) or when `mode != 0` adding `65536u`. The contract repairs the `mode != 0` path by returning `None`. The contract also restricts input range to `-99..=99`, avoiding `abs()` overflow issues inherent to `i32::MIN` or large negatives in C.

## Step-by-step implementation

1.  **Implement `conv_u16_length`**:
    *   **Input:** `value: i32`, `mode: u8`.
    *   **Guard:** Check if `value < -99 || value > 99`. If true, return `None`.
    *   **Guard:** Check if `mode != 0 && mode != 1`. If true, return `None`.
    *   **Computation (Mode 0):**
        *   Calculate `abs_val = value.unsigned_abs()`. (Note: `i32::unsigned_abs()` is available in Rust 1.51+, or use `if value < 0 { -(value as i64) as u32 } else { value as u32 }` to be safe/explicit).
        *   Calculate `length = 50u32 + abs_val`.
        *   Use `let result = u16::try_from(length).ok();`.
        *   Return `result`.
    *   **Computation (Mode 1):**
        *   Return `None` immediately per contract.

2.  **Implement `main`**:
    *   Check `std::env::args().len() != 3`. If true, print `"invalid"` to stdout and exit with code 0.
    *   Get argument strings `argv[1]` and `argv[2]`.
    *   **Parse Value:**
        *   Implement validation matching C's `parse_arg`:
            *   Check first char is `'+'`, `'-'`, or `'0'..='9'`. If not, mark invalid.
            *   Parse using `i32::from_str_radix` or manual parsing to ensure no trailing chars.
            *   Specifically: `s.trim_matches(|c| c == '+' || c == '-' && s.len() > 1)` is risky. Better: check if string matches regex `/^[+-]?\d+$/` or manually iterate.
            *   Since C uses `strtol`, it handles `-` and digits. It rejects non-digit trailing chars.
            *   Rust approach: `let value_str = &args[1]; if !value_str.chars().all(|c| c.is_ascii_digit()) && !(value_str.starts_with('-') && value_str[1..].chars().all(|c| c.is_ascii_digit())) && ...` This is complex.
            *   Simpler robust approach for "base-10 integer with optional leading sign": Use `i32::from_str_radix(value_str, 10)`. Check if it returns an error or if the string contains non-digit chars (except optional leading +/-). Actually, standard `parse()` in Rust allows whitespace. We must reject whitespace.
            *   Correct logic:
                1. Check if string starts with `+` or `-`. If so, check remaining chars are digits. If not, invalid.
                2. If no sign, check all chars are digits.
                3. If valid format, parse `i32`.
                4. Check range `-99..=99`.
        *   If parsing fails or out of range, print `"invalid"` and exit 0.
    *   **Parse Mode:**
        *   Same validation logic as value but for range `0..=1`.
        *   If parsing fails or out of range, print `"invalid"` and exit 0.
    *   **Call Helper:**
        *   Call `conv_u16_length(value, mode)`.
    *   **Output:**
        *   If `Some(u)`, print `"{u}\n"` to stdout.
        *   If `None`, print `"invalid conversion\n"` to stdout.
    *   Exit with code 0.

3.  **Constraints**:
    *   No external crates. Use only `std`.
    *   `main` must be in `src/main.rs`. Helper in `lib.rs` or `main.rs` (public).

## Rust ownership and safety decisions

*   **Integer Safety**: The C code uses `abs(value)` which is undefined for `i32::MIN`. The contract restricts value to `-99..=99`, so this is safe. In Rust, use `value.unsigned_abs()` or `if value < 0 { -(value as i64) as u32 }` to avoid overflow issues if the range were wider, though within `-99..=99`, `(value.abs() as u32)` is also safe because `i32::abs()` on `-99` is `99`.
*   **Conversion Safety**: The contract explicitly demands `u16::try_from(length).ok()`. This handles potential overflow if `50 + abs(value)` exceeds `65535` (though with max input 99, `length` max is `149`, so it never overflows `u16`). The check is required by contract regardless.
*   **Mode Handling**: Mode is `u8`. The contract allows `0` and `1`. Any other value returns `None`. This simplifies the logic vs C which adds `65536u` for non-zero modes (causing wrap).
*   **String Parsing**: Avoid `std::env::args()` default whitespace trimming behavior in parsing. We must validate raw bytes/chars to reject trailing non-whitespace characters, mimicking `strtol`'s `end != text` check.

## Boundary cases and verification

1.  **Valid Mode 0, Positive Value:**
    *   Input: `10 0`
    *   Logic: `abs(10)=10`, `50+10=60`. `u16::try_from(60).ok()` is `Some(60)`.
    *   Output: `60\n`
2.  **Valid Mode 0, Negative Value:**
    *   Input: `-10 0`
    *   Logic: `abs(-10)=10`, `50+10=60`.
    *   Output: `60\n`
3.  **Valid Mode 0, Zero Value:**
    *   Input: `0 0`
    *   Logic: `abs(0)=0`, `50+0=50`.
    *   Output: `50\n`
4.  **Mode 1 (Invalid Conversion):**
    *   Input: `10 1`
    *   Logic: `mode != 0` guard fails? No, guard passes for value. Mode check passes? Yes, mode is 1 which is allowed in the *guard* check (`mode != 0 && mode != 1` is false). Wait, contract says "return None for ... mode other than 0 or 1". So mode 1 is a valid *input* to the function, but the logic inside returns `None`.
    *   Output: `invalid conversion\n`
5.  **Out of Range Value:**
    *   Input: `100 0`
    *   Logic: Parse succeeds, but range check `-99..=99` fails in `main`.
    *   Output: `invalid\n`
6.  **Invalid Mode:**
    *   Input: `10 2`
    *   Logic: Parse succeeds, but range check `0..=1` fails in `main`.
    *   Output: `invalid\n`
7.  **Malformed Argument (Non-digit):**
    *   Input: `a0 0`
    *   Logic: Parse fails.
    *   Output: `invalid\n`
8.  **Trailing Characters:**
    *   Input: `10x 0`
    *   Logic: Parse fails (trailing 'x').
    *   Output: `invalid\n`
9.  **Kani/Verifier Direct Call:**
    *   Call `conv_u16_length(500, 0)`. Value `500` is outside `-99..=99`. Returns `None`.
    *   Call `conv_u16_length(0, 2)`. Mode `2` is invalid. Returns `None`.
    *   Call `conv_u16_length(-50, 0)`. Value `-50` is in range. Mode 0. Returns `Some(95u16)`.
