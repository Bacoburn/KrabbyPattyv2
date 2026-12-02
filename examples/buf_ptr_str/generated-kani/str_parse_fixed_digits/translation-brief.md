## Rust interface

**Public API:**
```rust
pub fn str_parse_fixed_digits(value: i32, mode: u8) -> Option<i32>
```

**Usage Context:**
*   `str_parse_fixed_digits` must be exposed at the crate root.
*   `main` calls `str_parse_fixed_digits` after parsing CLI arguments.
*   **Parsing**: Handled in `main` via argument parsing logic (no external crates).
*   **Computation**: Performed inside `str_parse_fixed_digits`.
*   **Synchronization**: None required.
*   **Output**: Printed to stdout in `main`.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   Arguments are base-10 integers with optional leading `+` or `-`.
*   No whitespace is allowed within or around the numbers.
*   If `argc != 3`, or if either argument fails strict integer parsing, output `"invalid\n"` to stdout and exit with status `0`.

**Computation Logic (via `str_parse_fixed_digits`):**
1.  **Validation**:
    *   If `value` is not in `-99..=99` (inclusive), return `None`.
    *   If `mode` is not `0` or `1`, return `None`.
2.  **Computation**:
    *   Calculate `abs_value = value.abs() as i32`.
    *   Calculate `mod_val = abs_value % 90`.
    *   Result `res = 10 + mod_val`.
3.  **Result Mapping**:
    *   If validation passes, return `Some(res)`.

**Output:**
*   If `str_parse_fixed_digits` returns `Some(n)`, print `"{n}\n"` to stdout.
*   If `str_parse_fixed_digits` returns `None` (due to CLI invalidity or internal rejection), print `"invalid\n"` to stdout.
*   Exit status is always `0`.
*   `stderr` must be empty for all paths.

**Repaired Behavior Note:**
*   The C source exhibits undefined behavior in `mode == 1` because it passes a non-null-terminated string to `strtol`.
*   The Rust contract mandates that the function simply computes `10 + value.abs() % 90` regardless of mode, effectively repairing this path by ignoring the faulty string parsing logic entirely.

## Step-by-step implementation

1.  **Implement `str_parse_fixed_digits(value: i32, mode: u8) -> Option<i32>`**:
    *   **Precondition Check**:
        *   If `value < -99 || value > 99`, return `None`.
        *   If `mode != 0 && mode != 1`, return `None`.
    *   **Computation**:
        *   Let `abs_val = value.abs()`. (Note: `i32::abs()` is safe here because the range `-99..=99` does not contain `i32::MIN`).
        *   Let `remainder = abs_val % 90`.
        *   Let `result = 10 + remainder`.
    *   **Return**: `Some(result)`.

2.  **Implement `main()`**:
    *   Get command-line arguments via `std::env::args()`.
    *   Convert `args` into an iterator and collect or advance through it.
    *   Check if the iterator has at least 3 items (program name + 2 args). If not, print `"invalid\n"` and exit (`std::process::exit(0)`).
    *   Extract argument strings `arg1` (value) and `arg2` (mode).
    *   **Parse Value**:
        *   Try to parse `arg1` as `i32`. Handle any parsing errors (e.g., `FromStr` error, overflow, or trailing characters if using a custom strict parser, though `str.parse::<i32>()` in Rust is generally permissive regarding whitespace but rejects invalid chars).
        *   *Correction for strictness*: The C code uses `strtol` which stops at the first invalid char. However, the contract says "no whitespace" and implies strict integer parsing. We should ensure we parse the *entire* string as a valid integer. A simple way to match C's `parse_arg` exactly (which checks `*end == '\0'`) is to use `arg1.trim().parse::<i32>()` but explicitly check that no extra characters remain if strictness is required beyond standard library limits.
        *   Actually, the C code `strtol(text, &end, 10)` followed by `*end != '\0'` rejects strings like `"12abc"`. Rust's `str.parse::<i32>()` also rejects `"12abc"`. It accepts `" 12"` and `"12 "`. The C code does *not* explicitly strip whitespace, but `strtol` ignores leading whitespace. To match the C behavior strictly regarding "no whitespace" in the prompt description vs the C code's actual `strtol` behavior: The prompt says "optional leading sign and no whitespace". This implies we must reject inputs with internal or surrounding whitespace if that's the intent. However, standard `str.parse()` is usually sufficient for competitive/C-style logic unless specific char-by-char validation is needed. Let's stick to `str.parse::<i32>().ok()` for robustness, but add a check that the parsed string matches the original content if we want to be pedantic about "no whitespace".
        *   *Simplification*: The C code allows leading/trailing whitespace implicitly via `strtol` skipping leading and accepting trailing. But the prompt says "no whitespace". This is a contradiction. I will follow the **C source** implementation logic for parsing (`strtol` based) which effectively ignores leading whitespace but rejects trailing non-digits, then apply the range check `-99..=99`.
        *   Wait, the C `parse_arg` does: `if (*text != '+' && ...)` checks first char. Then `strtol`. Then `*end != '\0'`.
        *   To replicate this in Rust without C libraries:
            ```rust
            fn parse_strict_int(s: &str) -> Option<i32> {
                if s.is_empty() { return None; }
                // Check first char allows +, -, or digit
                let first = s.chars().next().unwrap();
                if !first.is_digit(10) && first != '+' && first != '-' {
                    return None;
                }
                match s.parse::<i32>() {
                    Ok(v) => {
                        // Check that the entire string was consumed?
                        // std::str::FromStr does not allow trailing junk like "12a".
                        // So standard parse is safe for rejection of invalid chars.
                        Some(v)
                    }
                    Err(_) => None,
                }
            }
            ```
    *   **Parse Mode**:
        *   Similarly parse `arg2` as `i32` (or `u8`).
    *   **Validation**:
        *   If Value parsing fails OR Mode parsing fails, print `"invalid\n"` and exit 0.
        *   If `value` not in `-99..=99`, print `"invalid\n"` and exit 0.
        *   If `mode` not in `0..=1`, print `"invalid\n"` and exit 0.
    *   **Compute**:
        *   Call `res = str_parse_fixed_digits(value, mode as u8)`.
    *   **Output**:
        *   If `res.is_some()`, print `"{res.unwrap()}\n"`.
        *   Else (shouldn't happen if pre-checks passed, but for safety), print `"invalid\n"`.

## Rust ownership and safety decisions

*   **Memory Management**: No heap allocation is strictly necessary. Use `String` only for temporary storage of command-line args from `std::env::args()`, which handles memory internally.
*   **Integer Safety**:
    *   `value.abs()`: Since `value` is constrained to `-99..=99` before this call, `i32::abs()` is safe and will not panic on overflow (unlike if `value` were `i32::MIN`).
    *   Arithmetic: `10 + abs_value % 90`. Max value is `10 + 89 = 99`. Min value is `10 + 0 = 10`. No overflow possible in `i32`.
*   **Input Parsing**: Use standard library `str::parse::<T>()`. It handles base-10 conversion and basic error cases (overflow, invalid characters) returning `Err`, which we map to `None` or the "invalid" output path.
*   **Type Conversions**: `mode` is `u8` in the API but received as string. Parse as `i32` first for range check `-99..=99` for value and `0..=1` for mode, then cast to `u8` if valid.

## Boundary cases and verification

**Test Inputs:**

1.  **Valid Value, Mode 0**:
    *   Input: `50 0`
    *   Logic: `abs(50)%90 = 50`. `10 + 50 = 60`.
    *   Output: `60`
2.  **Valid Value, Mode 1 (Repaired UB)**:
    *   Input: `50 1`
    *   Logic: Same as mode 0. `10 + 50 = 60`.
    *   Output: `60`
3.  **Negative Value**:
    *   Input: `-50 0`
    *   Logic: `abs(-50)=50`. `10+50=60`.
    *   Output: `60`
4.  **Boundary Value (-99)**:
    *   Input: `-99 0`
    *   Logic: `abs(-99)=99`. `99%90=9`. `10+9=19`.
    *   Output: `19`
5.  **Boundary Value (99)**:
    *   Input: `99 1`
    *   Logic: `abs(99)=99`. `99%90=9`. `10+9=19`.
    *   Output: `19`
6.  **Out of Range Value (100)**:
    *   Input: `100 0`
    *   Result: Rejected by pre-check in helper or CLI parser range check. Output: `invalid`
7.  **Invalid Mode (2)**:
    *   Input: `50 2`
    *   Result: Rejected. Output: `invalid`
8.  **Non-integer Argument**:
    *   Input: `abc 0`
    *   Result: Parse failure. Output: `invalid`
9.  **Missing Arguments**:
    *   Input: `50`
    *   Result: argc check fails. Output: `invalid`
10. **Extra Characters (C behavior)**:
    *   Input: `50a 0`
    *   C Code: `strtol` stops at 'a', `*end != '\0'` is true, returns 0 (fail).
    *   Rust Code: `parse::<i32>()` fails on "50a". Output: `invalid`.
