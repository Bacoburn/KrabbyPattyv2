## Rust interface

The crate root must expose the following public function:

```rust
pub fn fmt_dynamic_width(value: i32, mode: u8) -> Option<usize>
```

**Call Sites:**
*   `main`: Must call `fmt_dynamic_width` to compute the width. If `None`, print `invalid\n`. If `Some(width)`, format `'X'` right-aligned in a field of that width and print `\n`.
*   **Parsing**: The CLI layer handles argument count (`argc == 3`), base-10 integer parsing with optional leading sign, and range validation.
*   **Computation**: `fmt_dynamic_width` contains the domain check (`-99..=99`) and mode check (`0` or `1`). It computes `(1 + value.abs() % 6) as usize`.
*   **Output**: The CLI layer handles printing the formatted string and the newline.

## Observable behavior

**Input Consumption:**
*   **Arguments**: The program expects exactly 3 command-line arguments (`argv[0]`, `argv[1]`, `argv[2]`).
*   **VALUE (`argv[1]`)**: Base-10 integer, optional leading `+` or `-`. Must parse to an `i32` in range `-99..=99`. No trailing whitespace allowed.
*   **MODE (`argv[2]`)**: Base-10 integer, optional leading `+` or `-`. Must parse to exactly `0` or `1`. No trailing whitespace allowed.

**Validation Logic:**
1.  If `argc != 3`: Invalid.
2.  If `argv[1]` fails parsing (non-digit start except `+/`, conversion error, out of range `-99..=99`, extra chars): Invalid.
3.  If `argv[2]` fails parsing (same as above, but range `0..=1`): Invalid.
4.  Inside helper: If `value` is outside `-99..=99` or `mode` is not `0` or `1`, return `None`. (Note: The CLI already restricts these ranges, so this is a defensive check for direct callers).

**Output & Exit Status:**
*   **Success**: Print `'X'` right-aligned in a field of width $W = 1 + |value| \pmod 6$. Followed by `\n`. Example: if width is 3, output `  X\n`. Exit status `0`. Empty stderr.
*   **Invalid Input/Mode**: Print `invalid\n`. Exit status `0`. Empty stderr.

**Undefined Behavior Repair:**
*   The C source uses `(double)width` as the width argument to `%*s` in `printf` when `mode == 1`. This is technically undefined behavior in standard C because field widths expect `int`. The contract specifies that Mode 1 should still function predictably. In Rust, we calculate the same numeric width `1 + value.abs() % 6` and use it as a `usize` for formatting. The output for Mode 1 must be identical to Mode 0 for the same value: right-aligned `'X'` in the calculated field.

## Step-by-step implementation

1.  **Implement `fmt_dynamic_width`**:
    *   Input: `value: i32`, `mode: u8`.
    *   Check: If `value < -99 || value > 99`, return `None`.
    *   Check: If `mode != 0 && mode != 1`, return `None`.
    *   Compute `abs_val`: Use `value.unsigned_abs()` or manual check for `i32::MIN` (though `-99` is safe). Let's use `(value as i32).wrapping_abs()` to be safe, but since range is checked, `if value == i32::MIN { ... } else { value.abs() }` is precise. Given limits are -99..99, `value.abs()` is safe.
    *   Compute `width`: `(1 + (abs_val % 6)) as usize`.
    *   Return `Some(width)`.

2.  **Implement `main`**:
    *   Check `std::env::args().count() != 3`. If true, print `invalid\n` and exit `0`.
    *   Get `argv[1]` and `argv[2]`.
    *   **Parse VALUE**:
        *   Call a helper or inline logic.
        *   Check for empty string.
        *   Check first char: if it is not `+`, `-`, or `'0'..'9'`, reject.
        *   Use `str::parse::<i32>()`. If Err, reject.
        *   Check range `-99..=99`. If out of bounds, reject.
    *   **Parse MODE**:
        *   Check for empty string.
        *   Check first char constraints (same as above).
        *   Use `str::parse::<u8>()` or `i32` then cast/check. Since range is 0-1, parsing as `i32` and checking range is safer to avoid overflow on large inputs before range check. Let's parse as `i64` to be safe against massive numbers in the string, then check range `0..=1`.
        *   If not in `0..=1`, reject.
    *   **Call Helper**:
        *   `let width_opt = fmt_dynamic_width(parsed_value, parsed_mode);`
    *   **Output**:
        *   If `width_opt.is_none()`: Print `invalid\n`.
        *   If `Some(w)`: Print `{X: >w$}\n`.

**Pseudocode for Parsing Helper (to be used in main or as a separate private fn):**

```rust
fn parse_signed_int(s: &str, min: i32, max: i32) -> Option<i32> {
    if s.is_empty() { return None; }
    let first = s.chars().next().unwrap();
    if !matches!(first, '+' | '-' | '0'..='9') {
        return None;
    }
    let val: i64 = match s.parse() {
        Ok(v) => v,
        Err(_) => return None,
    };
    if val < (min as i64) || val > (max as i64) {
        return None;
    }
    Some(val as i32)
}
```
*Note: The contract says "optional leading sign and no whitespace". `str::parse` handles this natively, but we must pre-validate the first char to match the C logic exactly (e.g., rejecting `+0X10`). Actually, C's `strtol` with base 10 rejects hex. `i32::from_str_radix` or standard `parse` works for base 10. The critical constraint is the first char check in C.*

## Rust ownership and safety decisions

*   **Arguments**: Passed by value (`i32`, `u8`) to the helper. No lifetime issues.
*   **CLI Args**: `std::env::args()` returns an iterator yielding `String`s. We access them via indexing or `nth()`. This is safe but panics if indices don't exist. We must check length first.
*   **Parsing**: Use `str::parse` which handles the digit-to-int conversion safely. The manual first-char check prevents issues with inputs like `"12a"` where `parse` might succeed partially? No, `i32::from_str` requires the whole string to be valid for integer parsing. However, C's `strtol` allows trailing characters (stopped at non-digit). The contract says "no whitespace" and implies strict validity via "invalid".
    *   *Correction*: C checks `*end != '\0'`. This means *all* characters must be consumed. Standard `i32::from_str` does exactly this: it fails if there are trailing non-whitespace characters? No, `parse` succeeds on `"12 "` (with whitespace) usually? No, `FromStr` for primitives requires the whole string to match the pattern unless specified otherwise. Actually, `str.parse::<i32>()` fails if there is trailing garbage like `"12x"`. It succeeds for `"  12"`? Yes, it trims whitespace.
    *   *Strict Match*: The C code checks `*end != '\0'`. If the input is `" 12"`, `strtol` might skip spaces depending on locale? No, `strtol` skips leading whitespace. But the contract says "no whitespace". We should likely trim or reject if we want to be pedantic, but usually CLI args don't have internal whitespace.
    *   *Simpler Approach*: Use `s.trim()`. If `trim()` != `s`, it has surrounding whitespace. The C code doesn't explicitly reject surrounding whitespace in the `parse_arg` check except via the first char check? No, `strtol` skips leading whitespace. So `" 12"` would be parsed as `12`. However, the contract says "no whitespace". To adhere strictly to "optional leading sign and no whitespace" as a description of the *valid* format, we might just use `parse` and if it succeeds, it's valid. But wait, C's `parse_arg` checks the *first* char of `text`. If `text` is `" 12"`, first char is space -> returns 0 (invalid). So we must reject surrounding whitespace.
    *   *Implementation*: Check `s.len() > 0 && !s.chars().all(|c| c.is_ascii_whitespace())`? Or just check `s.trim()` length vs original? Simplest: Ensure the string doesn't contain spaces. Or just rely on the first char check in C logic which implies no leading spaces. For trailing, C checks `\0`. In Rust, `parse` succeeds only if the whole string is consumed. So `s.parse::<i32>()` is effectively checking "no trailing garbage". The only mismatch is leading whitespace. We must ensure `s.trim_start() == s` and `s.trim_end() == s`? No, just check first char is digit/sign, and last char (if length > 1) is digit.
    *   Let's stick to the contract: "optional leading sign and no whitespace". This implies we should reject inputs with spaces. We can check `s.contains(' ')`. If yes, invalid. Then use `parse`.

*   **Output**: Use `format!("{:>width$}", 'X')` or write directly to stdout.
*   **Traits**: `std::fmt::Write`, `std::str::FromStr`.

## Boundary cases and verification

1.  **Minimum Valid Input**: `VALUE=-99 MODE=0`.
    *   Width: `1 + 99 % 6 = 1 + 3 = 4`.
    *   Output: `   X\n`.
2.  **Maximum Valid Input**: `VALUE=99 MODE=1`.
    *   Width: `4`.
    *   Output: `   X\n`. (Mode 1 repaired behavior matches Mode 0).
3.  **Zero Value**: `VALUE=0 MODE=0`.
    *   Width: `1 + 0 % 6 = 1`.
    *   Output: `X\n`.
4.  **Overflow/Bounds in Helper**: Call `fmt_dynamic_width(i32::MAX, 0)`.
    *   Should return `None`.
5.  **Invalid Mode**: `VALUE=10 MODE=2`.
    *   Should return `None` (or invalid if parsed as i32 first? Contract says mode is u8 in signature, but CLI parses int. CLI restricts to 0-1. Helper rejects !=0/1).
6.  **Trailing Garbage**: `VALUE=10x MODE=0`.
    *   `parse::<i32>()` on `"10x"` fails -> Invalid.
7.  **Leading Space**: `VALUE=" 10" MODE=0`.
    *   First char is space -> Invalid (matches C logic).
8.  **Empty String**: `VALUE="" MODE=0`.
    *   Empty string check -> Invalid.
