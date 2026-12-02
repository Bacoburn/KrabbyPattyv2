## Rust interface

The crate root must expose the following public function and a `main` entry point.

```rust
/// Formats a wide-character concept based on value and mode.
/// Returns None if value is out of bounds or mode is invalid.
pub fn fmt_wide_character(value: i32, mode: u8) -> Option<u8>

fn main() {
    // Parses CLI args, calls fmt_wide_character, prints result or "invalid".
}
```

*   **`fmt_wide_character`**: The core helper. Called by `main` for output and potentially directly by verification tools (Kani). It encapsulates validation and computation.
*   **`main`**: Handles CLI parsing (`VALUE MODE`) and I/O.
*   **Parsing/Validation**: Belongs in a private helper or inline in `main` before calling the public API. The contract mandates that invalid arguments result in printing `"invalid\n"` and exiting 0.
*   **Computation**: Performed inside `fmt_wide_character`.
*   **Output**: Performed in `main`.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments via `std::env::args()`.
*   `argv[1]` is parsed as an integer (`VALUE`) with range `-99..=99`.
*   `argv[2]` is parsed as an integer (`MODE`) with range `0..=1`.
*   Parsing rules: Optional leading `+` or `-`, followed by digits. No whitespace allowed within the number representation. The entire string must be consumed (no trailing characters).

**Validation & Rejection:**
*   If `argc != 3`, print `invalid\n`, exit 0.
*   If either argument fails base-10 parsing, is out of range (`VALUE` outside `-99..=99`, `MODE` outside `0..=1`), or has trailing garbage, print `invalid\n`, exit 0.
*   Invalid arguments map to the CLI output `"invalid"`. The public helper `fmt_wide_character` also returns `None` for these cases (`value < -99 || value > 99` or `mode != 0 && mode != 1`).

**Computation & Output:**
*   **Mode 0**: Computes `byte = b'a' + (value.abs() % 26)` as a `u8`. Prints the corresponding ASCII character followed by `\n`.
*   **Mode 1**: The C source has undefined behavior (`printf("%ls\n", letter)` passes an int/wint_t where a wide string pointer is expected). The contract mandates a "repaired" behavior: Compute the same byte as Mode 0 (`b'a' + (value.abs() % 26)`) and print it as an ASCII character followed by `\n`.
*   **Result**: If the helper returns `Some(byte)`, convert to char via `char::from(byte)` and print.

**Exit Status:**
*   All paths (success, invalid input) exit with status 0.
*   stderr is empty in all paths.

## Step-by-step implementation

1.  **CLI Parsing Helper**: Create a private helper `parse_int_clamp(s: &str, min: i32, max: i32) -> Option<i32>` or inline logic.
    *   Check if string starts with `+` or `-`. If not, check if it starts with `0-9`. If neither, return `None`.
    *   Use `i32::from_str_radix` or manual parsing. Given the constraints (`-99..=99`), simple parsing is safe from overflow.
    *   Verify that the parsed value is within `[min, max]`.
    *   Verify that the entire string was consumed (no trailing non-whitespace chars). Note: CLI args are strings; ensure no extra characters exist after the digits/sign.

2.  **Main Entry Point**:
    *   Get arguments via `std::env::args().collect::<Vec<String>>()`.
    *   Check length is exactly 3. If not, print `"invalid"` and exit(0).
    *   Parse `argv[1]` as `value` (range `-99..=99`). If invalid, print `"invalid"` and exit(0).
    *   Parse `argv[2]` as `mode` (range `0..=1`). If invalid, print `"invalid"` and exit(0). Note: `u8` is sufficient for storage if validated against 0/1.

3.  **Helper Implementation (`fmt_wide_character`)**:
    *   **Preconditions Check**:
        *   If `value < -99 || value > 99`, return `None`.
        *   If `mode != 0 && mode != 1`, return `None`.
    *   **Computation**:
        *   Compute absolute value: `let abs_val = value.wrapping_abs() as u32;` (Note: `i32::abs()` panics on `MIN`, but `-99..=99` is safe. Use `value.abs()`).
        *   Compute index: `let idx = abs_val % 26u32;`
        *   Compute byte: `let base = b'a'; let result = (base + idx as u8) % 128;` (Simpler: `base + idx as u8` since `idx < 26`).
        *   Return `Some(result)`.

4.  **Output**:
    *   Call `fmt_wide_character(value, mode)`.
    *   If `Some(byte)`: Create char `char::from(byte)` and print with newline.
    *   If `None`: Print `"invalid"` with newline.
    *   Exit with status 0.

## Rust ownership and safety decisions

*   **Integers**: The C source uses `int` (typically 32-bit) and `wint_t`. Rust `i32` matches `value`. `u8` matches `mode` after validation.
*   **Absolute Value**: In C, `abs(value)` for `INT_MIN` is undefined behavior. However, the input range is restricted to `-99..=99`. Safe Rust `i32::abs()` panics on `MIN_VALUE`. Since we validate `-99..=99`, `value.abs()` is safe and will not panic.
*   **Overflow**: The computation `(base + idx)` where `base` is `'a'` (97) and `idx` is `< 26` results in values between 97 and 122. These fit comfortably in `u8`. No wrapping or overflow checks are needed for the logic itself.
*   **String Parsing**: Use `str::parse::<i32>()` followed by validation of range, or manual parsing to strictly enforce the "no trailing whitespace/chars" rule if `from_str_radix` allows them (it usually doesn't allow trailing chars). Actually, `i32::from_str_radix` does *not* allow trailing characters. So checking `value == parsed && s == formatted_string` is a robust way to ensure no extra input. Alternatively, check that after stripping the optional sign, the remaining string parses successfully and matches the input length.
    *   Simpler approach for strict CLI parsing:
        ```rust
        let val = s.parse::<i32>();
        if val.is_err() { return None; }
        // Check range
        if val.unwrap() < min || val.unwrap() > max { return None; }
        // Ensure no trailing characters? from_str_radix(10) does not allow them.
        // However, it allows leading whitespace. We must trim or check manually.
        // The C code checks first char. Let's mimic strictness:
        // Check if string is valid integer representation manually or use regex/trim.
        // Contract says "no whitespace". So s.trim() != s implies invalid? 
        // Actually, C's strtol skips leading whitespace. The prompt says "no whitespace".
        // We must reject strings with internal or trailing non-digits.
        ```
    *   **Refined Parsing**: Check that the string consists of an optional `+`/`-` followed by one or more digits, and nothing else.

## Boundary cases and verification

*   **Value -99**: `abs(99) % 26 = 21`. `'a' + 21 = 'v'`. Output `v\n`.
*   **Value 0**: `abs(0) % 26 = 0`. `'a' + 0 = 'a'`. Output `a\n`.
*   **Value 99**: `abs(99) % 26 = 21`. `'a' + 21 = 'v'`. Output `v\n`.
*   **Value -26**: `abs(26) % 26 = 0`. Output `a\n`.
*   **Value 26**: `abs(26) % 26 = 0`. Output `a\n`.
*   **Mode 1 (Repaired)**: Value 5, Mode 1. `abs(5)%26 = 5`. `'a'+5 = 'f'`. Output `f\n`. (Matches Mode 0).
*   **Invalid Mode**: Mode 2. Helper returns `None` -> CLI prints `invalid\n`.
*   **Value Out of Bounds**: Value 100. Helper returns `None` -> CLI prints `invalid\n`.
*   **Empty String**: Parsing fails -> `invalid\n`.
*   **Non-numeric Characters**: Parsing fails -> `invalid\n`.
*   **Trailing Whitespace/Chars**: If the C code's `strtol` behavior is mimicked strictly, leading whitespace is skipped. But the contract says "no whitespace". We must enforce that the input string has no whitespace. `s.chars().any(char::is_whitespace)` -> invalid.
*   **Contract Verification**: The verifier calls `fmt_wide_character` directly. Ensure it handles `-99..=99` and `0,1` correctly returning `Some`. It should return `None` for `value=100` or `mode=2`.
