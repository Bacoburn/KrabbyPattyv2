## Rust interface

*   **Public Helper**: `pub fn str_exact_fill(value: i32, mode: u8) -> Option<i32>`
    *   Called by `main`.
    *   **Purpose**: Core logic. Handles input validation (bounds for value, valid modes), computation (buffer filling, length calculation), and returns the result or `None` for invalid inputs.
*   **CLI Entry Point**: `fn main()`
    *   Called by the runtime.
    *   **Purpose**: Parses `argv[1]` and `argv[2]`, calls `str_exact_fill`, formats output, and exits with status 0.

**Placement**:
*   Parsing/Validation: `main`.
*   Computation/Sync/Output Logic: `str_exact_fill`.
*   Output Formatting: `main`.

## Observable behavior

**Input Consumption**:
*   Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   `argc` must be 3. If not, output "invalid\n".
*   Argument format: Base-10 integers, optional leading `+` or `-`, no whitespace.
*   Range for `VALUE`: `-99` to `99`.
*   Range for `MODE`: `0` to `1`.

**Parsing Rules**:
*   If parsing fails (non-digit after sign, out of range, extra characters): Output "invalid\n".
*   Trailing data in argument strings is invalid (e.g., "12a" rejects).

**Computation Logic (`str_exact_fill`)**:
*   **Validation**:
    *   If `value` not in `-99..=99`: Return `None`.
    *   If `mode` not `0` or `1`: Return `None`.
*   **Mode 0 (Defined)**:
    *   Buffer length = 3.
    *   Code bytes: `b'R'`, `b'S'`, `b'0' + (abs(value) % 10)`.
    *   Buffer filled with these 3 bytes. The 4th byte remains `\0` (implicit default in Rust struct init or explicit).
    *   Result: Length of string is 3 (stops at `\0`).
*   **Mode 1 (Repaired UB)**:
    *   Buffer length = 4.
    *   Code bytes: `b'R'`, `b'S'`, `b'0' + (abs(value) % 10)`, `b'!'`.
    *   Buffer filled with these 4 bytes. **Crucial**: No null terminator is written because the buffer is fully occupied and no padding `\0` exists if we strictly copy 4 bytes into a 4-byte array without initialization. However, the C code uses `strlen` on a buffer that might not be null-terminated if `memcpy` fills it completely.
    *   **Contract Repair**: The C code has UB here because `strlen` expects a null terminator. The contract specifies Mode 1 returns `Some(4)`. This implies we treat the result as the length of the filled buffer, not a string search for `\0`.
*   **Result**:
    *   Success: Print `<i32>\n`.
    *   Failure/Invalid Input: Print "invalid\n".

**Output & Exit Status**:
*   All paths exit with status 0.
*   `stderr` is always empty.
*   `stdout` contains either the number or "invalid", followed by a newline.

## Step-by-step implementation

1.  **Implement `str_exact_fill`**:
    *   **Preconditions/Validation**:
        *   Check `value < -99 || value > 99`. If true, return `None`.
        *   Check `mode != 0 && mode != 1`. If true, return `None`.
    *   **Compute Absolute Value**:
        *   `let abs_val = value.unsigned_abs();` (or manual check for MIN_INT edge case, though -99 is safe).
        *   `let digit = (abs_val % 10) as u8;`
        *   `let char_code = b'0' + digit;`
    *   **Mode Handling**:
        *   **If Mode == 0**:
            *   Create a fixed-size array `[u8; 4]`.
            *   Initialize with zeros: `[0, 0, 0, 0]`.
            *   Copy first 3 bytes: `buffer[0] = b'R'; buffer[1] = b'S'; buffer[2] = char_code;`
            *   The buffer is now `['R', 'S', <digit>, '\0']`.
            *   Return `Some(3)`. (Note: We don't need to scan for `\0`, the contract dictates 3).
        *   **If Mode == 1**:
            *   Create a fixed-size array `[u8; 4]`.
            *   **Do not** initialize with zeros if we want to strictly follow "fill every slot". However, to be safe and predictable, let's initialize it.
            *   Copy first 4 bytes: `buffer[0] = b'R'; buffer[1] = b'S'; buffer[2] = char_code; buffer[3] = b'!';`
            *   **Result**: The contract specifies `Some(4)`. This is a repaired behavior for the C `strlen` UB. We return 4 directly.
    *   **Return**: `Some(result)`.

2.  **Implement `main`**:
    *   Access `env::args()`.
    *   Check `args.len() != 3`. If so, print "invalid\n" and exit 0.
    *   Get `arg1 = args[1]`, `arg2 = args[2]`.
    *   **Parse `VALUE`**:
        *   Call helper function `parse_i32(arg1, -99, 99)`.
        *   If parsing fails, print "invalid\n" and exit 0.
    *   **Parse `MODE`**:
        *   Call helper function `parse_u8(arg2, 0, 1)`.
        *   If parsing fails, print "invalid\n" and exit 0.
    *   **Call Helper**:
        *   `let result = str_exact_fill(value, mode);`
    *   **Output**:
        *   If `result.is_none()`, print "invalid\n".
        *   If `Some(val)`, print `"{val}\n"`.

3.  **Helper: `parse_i32(text: &str, min: i32, max: i32) -> Option<i32>`**:
    *   Check if text is empty? C code checks first char.
    *   First char must be `+`, `-`, or `0-9`. If not, return `None`.
    *   Use `i32::from_str_radix`? No, `strtol` handles signs automatically. Better to use `text.parse::<i32>().ok()`?
    *   **Strict C behavior**:
        *   The C code uses `strtol`. It allows `+10`, `-10`.
        *   It checks `end == text` (no conversion) or `*end != '\0'` (trailing chars).
        *   Rust `parse::<i32>()` is stricter on whitespace? No, it doesn't allow trailing. But it might reject leading `+`? No, `i32::from_str` accepts signs.
        *   However, `strtol` in C allows "10a" if not checked against `\0`. The C code *does* check `*end != '\0'`.
        *   So: `let (trimmed, end) = ...`? No, simple parse might work, but we must ensure no trailing content.
        *   Actually, `text.parse::<i32>()` returns error if there are non-digit characters other than sign at start. It stops at first invalid char for some types? No, `parse` requires full string match.
        *   Wait, `strtol` stops at first invalid char. `parse` requires the whole string to be valid? Yes, usually. But `i32::from_str_radix(text, 10)` might leave trailing data if not checked.
        *   **Best approach**: Use `text.parse::<i32>().ok()` AND check that the string was fully consumed? No, `parse` consumes the whole string. If there are trailing chars, it fails.
        *   Does C allow "10 " (space at end)? No, `*end != '\0'`.
        *   So `text.parse::<i32>()` is effectively equivalent for valid base-10 integers with signs, provided the string doesn't have trailing garbage that `parse` would reject (which it does).
        *   One edge case: C `strtol` on " 10" ignores leading whitespace? No, C `strtol` skips leading whitespace. Rust `i32::from_str` does **not** skip leading whitespace.
        *   **Correction**: We must match C behavior. If the input is " 10", C parses it as 10. Rust `parse` fails.
        *   So we need a manual parse or strip whitespace? No, C `strtol` skips leading whitespace.
        *   Let's implement a strict parser to mimic C `strtol` + bounds check:
            1.  Check first char for sign/number.
            2.  Iterate through remaining chars. If non-digit, break.
            3.  Check if we consumed the whole string? No, `strtol` stops at first invalid. But the C code checks `*end == '\0'`. So effectively, no trailing characters allowed after the number.
            4.  Leading whitespace: C skips it. Rust `parse` does not.
            5.  **Implementation**: Use `str::trim_start()`? No, that strips all whitespace. `strtol` only strips leading whitespace then parses digits.
            6.  Actually, looking at C `strtol`: It skips leading whitespace, then expects optional sign, then digits. Then stops at first non-digit.
            7.  The C code checks `*end != '\0'`. This means after the number, there must be nothing.
            8.  So, valid inputs: "10", "-10", "+10", " 10" (leading space). Invalid: "10 ", "1a".
            9.  **Rust Strategy**:
                *   Check if string is empty -> fail.
                *   Check first char: if whitespace, skip? No, we need to handle the `strtol` behavior precisely.
                *   Let's use `text.parse::<i32>()`. Does it allow leading spaces? No.
                *   So we must mimic C's whitespace skipping for the start only? Or assume input has no whitespace per contract "no whitespace"?
                *   Contract says: "no whitespace". So we can rely on `parse::<i32>()` and check bounds.
                *   Wait, contract says "optional leading sign and **no whitespace**". This simplifies it. We don't need to handle leading spaces.
                *   So: `text.parse::<i32>().ok()` is sufficient for parsing, provided we check that the result is within `[min, max]`.
                *   But wait, does `parse` reject "10a"? Yes. Does it reject "10 "? Yes.
                *   So `let val = text.parse::<i32>().ok()` works.
                *   Then check `val >= min && val <= max`.

    *   **Helper: `parse_u8(text: &str, min: u8, max: u8) -> Option<u8>`**:
        *   Similar to above. `text.parse::<u8>().ok()` works given "no whitespace" constraint.
        *   Check bounds.

4.  **Output Logic**:
    *   Print via `println!`.

## Rust ownership and safety decisions

*   **Pointers/Buffers**: C uses raw arrays `char buffer[4]` and `const char code[4]`. In Rust, use fixed-size arrays `[u8; 4]` or slices. No heap allocation needed for the small buffer.
*   **Initialization**:
    *   Mode 0: The C buffer is `{0}` initialized. In Rust, `[0; 4]` does this. We then overwrite first 3 bytes. The 4th byte remains 0. `strlen` in C would find it at index 3. Result 3.
    *   Mode 1: The C buffer is `{0}` initialized. Then `memcpy` overwrites all 4 bytes with code bytes (no `\0` unless one of the code bytes is 0, which `b'!'` etc are not). So in C, `strlen` reads past buffer into stack garbage -> UB. Rust must explicitly return 4 as per contract repair.
*   **Signed Conversion**:
    *   `value` is `i32`. `abs(value)` can panic on `MIN_VALUE` (`-2147483648`). Since range is `-99..=99`, this is safe. Use `value.unsigned_abs()` for clarity.
*   **Bounds Checks**:
    *   Explicitly check `value` and `mode` in `str_exact_fill` before any computation.
*   **Safe Types**:
    *   Use `std::env::args()`.
    *   Use `std::str::FromStr`.
    *   Use `std::process::exit`.

## Boundary cases and verification

1.  **Value Limits**:
    *   Input: `-99 0` -> Output `3`. (Mode 0, low digit).
    *   Input: `99 0` -> Output `3`. (Mode 0, high digit).
    *   Input: `-100 0` -> Output `invalid`. (Out of bounds).
    *   Input: `100 0` -> Output `invalid`.
2.  **Mode Limits**:
    *   Input: `50 0` -> Output `3`.
    *   Input: `50 1` -> Output `4`. (Repaired UB path).
    *   Input: `50 2` -> Output `invalid`.
3.  **Sign Handling**:
    *   Input: `+10 0` -> Output `3`.
    *   Input: `-0 0` -> Output `3`. (`abs(-0)` is 0, digit '0').
4.  **Empty/Trailing Data**:
    *   Input: `` (empty arg) -> `parse` fails -> `invalid`.
    *   Input: `10a 0` -> `parse` fails -> `invalid`.
5.  **Verification Properties**:
    *   Mode 0 always returns 3.
    *   Mode 1 always returns 4 (contract repair).
    *   Exit code is always 0.
    *   No stderr output.
