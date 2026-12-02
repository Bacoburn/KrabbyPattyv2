## Rust interface

### Public API (`fmt_long_decimal`)
```rust
pub fn fmt_long_decimal(value: i32, mode: u8) -> Option<i64>
```
*   **Return**: `Some(wide_value)` for valid inputs, `None` for invalid.
*   **Validity Conditions**:
    *   `value` must be in range `-99..=99`.
    *   `mode` must be exactly `0` or `1`.
*   **Repaired Behavior**: Both valid modes return `3_000_000_000 + i64::from(value)`. The C undefined behavior in mode 1 is explicitly repaired to match the defined path of mode 0.

### Entry Point (`main`)
*   **Role**: Parse CLI arguments, call `fmt_long_decimal`, format output.
*   **Arguments**: Exactly 2 string arguments.
    *   Arg 1: `VALUE` (integer, optional sign, range -99 to 99).
    *   Arg 2: `MODE` (integer, value 0 or 1).
*   **Output Logic**:
    *   If parsing fails OR `fmt_long_decimal` returns `None`: Print `"invalid\n"` to stdout, exit code 0.
    *   If `fmt_long_decimal` returns `Some(result)`: Print `{result}\n` to stdout, exit code 0.
*   **Stderr**: Must remain empty (exit status 0).

## Observable behavior

### Input Consumption
1.  **Command Line Arguments**: The program expects exactly `argc == 3`. Any other count results in immediate `"invalid"` output.
2.  **Argument Parsing (`parse_arg` logic)**:
    *   **Leading Character**: Must be `'+'`, `'-'`, or `'0'..'9'`. If not, invalid.
    *   **Parsing**: Interpreted as base-10 integer.
    *   **Trailing Data**: The string must end exactly at the null terminator after conversion (`end == text` check in C implies no non-empty suffix allowed). Any trailing whitespace or characters make it invalid.
    *   **Range Check**:
        *   VALUE: `-99 <= value <= 99`.
        *   MODE: `0 <= mode <= 1`.
3.  **Empty/Truncated Input**: If a string is empty, the leading character check fails. If parsing consumes nothing (`end == text`), it fails.

### Output Specifications
*   **Success Case**: Base-10 decimal representation of `3_000_000_000 + value`, followed by `\n`.
    *   Example: Input `0 0` -> Output `3000000000\n`.
    *   Example: Input `-99 1` -> Output `2999999901\n`.
*   **Invalid Case**: String `invalid` followed by `\n`.
    *   Triggers on: Wrong arg count, non-integer format, out-of-range values, trailing garbage.
*   **Exit Status**: Always `0` for both success and invalid input paths.
*   **Stderr**: Must not be written to.

## Step-by-step implementation

1.  **Helper Function Implementation (`fmt_long_decimal`)**
    *   **Input Validation**:
        *   Check if `value < -99` or `value > 99`. If true, return `None`.
        *   Check if `mode != 0` and `mode != 1`. If true, return `None`.
    *   **Computation**:
        *   Compute `const BASE: i64 = 3_000_000_000;`
        *   Convert value to i64: `let val_i64: i64 = value as i64;`
        *   Calculate result: `BASE + val_i64`.
    *   **Return**: `Some(result)`.

2.  **Main Function Entry Point**
    *   Check `std::env::args().count()`. It must be exactly 3 (program name + 2 args). If not, print `"invalid"` and exit 0.
    *   Retrieve argument strings for index 1 and 2.

3.  **Argument Parsing (Inline or Helper)**
    *   Implement a robust integer parser that matches the C `parse_arg` logic:
        *   Check first char: `starts_with('+')`, `starts_with('-')`, or `chars().next().map_or(false, |c| c.is_ascii_digit())`.
        *   Use `i32::from_str_radix` or manual parsing. Crucially, verify that the string is **exactly** a valid integer.
            *   If using `str.parse::<i32>()`, ensure no extra whitespace or characters exist. Standard parser rejects trailing non-digit chars but accepts leading/trailing whitespace in some contexts; explicitly check length and content if needed, or rely on strict parsing. The C code uses `strtol` where `end == text` checks for empty parse.
            *   Specific C constraint: `if (end == text || *end != '\0')`. This means the entire string must be consumed by the number. Whitespace at start/end is **not** allowed because `strtol` skips leading whitespace, but `*text` check ensures no skipping, and `*end != '\0'` ensures nothing remains.
            *   Therefore: The string must match regex `^[+-]?[0-9]+$` (with care for overflow during parse if not using bounds checking first).
        *   Validate Range:
            *   For VALUE: Parsed `i32` must be within `[-99, 99]`.
            *   For MODE: Parsed `i32` must be `0` or `1`.
    *   If parsing fails at any stage (bad format, out of bounds), print `"invalid\n"` and exit 0.

4.  **Call Helper and Format Output**
    *   Call `fmt_long_decimal(parsed_value, parsed_mode)`.
    *   If `Some(v)`: Print `v` using `println!("{v}")` or `write!(stdout, "{}\n", v)`.
    *   If `None`: Print `"invalid\n"` and exit 0.

5.  **Exit**
    *   Exit with status code 0.

## Rust ownership and safety decisions

*   **Integer Conversions**:
    *   `value: i32` to `i64`: Use `as i64`. Since we validated `-99..=99`, no data loss or sign extension issues occur relative to the logic.
    *   `mode: u8`: Handled via direct comparison. No conversion needed for logic, but stored as `u8` in signature.
*   **Overflow Safety**:
    *   The constant `3_000_000_000` fits in `i64` (max ~9e18) and even `u32`. Adding `-99` to `99` to it results in `2_999_999_901 .. 3_000_000_099`. This is well within `i64::MIN..=i64::MAX`. No wrapping or checking needed for this specific arithmetic.
*   **String Ownership**:
    *   `std::env::args()` returns `Iter<String>`. We can take slices or clone strings as needed. For simplicity and safety, we can work with `&str` derived from the args.
*   **Error Representation**:
    *   Use `Option<i64>` for the helper to distinguish between "computable but invalid input" (if logic allowed) vs "computation failed". Here, `None` universally signals invalid input per contract.
*   **I/O Safety**:
    *   Use `std::io::stdout().write_all()` or `println!` for guaranteed output. Ensure no `eprintln!` is used to keep stderr empty.

## Boundary cases and verification

| Input (ARGV) | Expected Output | Reason / Branch |
| :--- | :--- | :--- |
| `prog 0 0` | `3000000000\n` | Min valid mode, value 0. Base case. |
| `prog -99 0` | `2999999901\n` | Lower bound of value range. |
| `prog 99 1` | `3000000099\n` | Upper bound of value, repaired mode 1. |
| `prog -100 0` | `invalid\n` | Value out of bounds (-99..=99). |
| `prog 100 0` | `invalid\n` | Value out of bounds. |
| `prog 0 2` | `invalid\n` | Mode out of bounds (must be 0 or 1). |
| `prog 0 -1` | `invalid\n` | Negative mode (fails `strtol` range check or sign check if parsed as unsigned, but here parsed as int then checked). Note: C `parse_arg` takes `int *out`, so `-1` parses to int, but fails `>= 0 && <= 1` check. |
| `prog 0` | `invalid\n` | Wrong argc count (2 != 3). |
| `prog a 0` | `invalid\n` | First char `'a'` fails initial check. |
| `prog +5 0` | `3000000005\n` | Explicit positive sign allowed by C logic (`*text == '+'`). |
| `prog -5 0` | `2999999995\n` | Negative sign. |
| `prog 05 0` | `3000000005\n` | Leading zero is valid digit. C `strtol` parses as decimal (no octal because radix 10). |
| `prog 5 0 ` | `invalid\n` | Trailing space: `*end != '\0'` fails in C. In Rust, ensure strict parsing or check length if using manual parse. If using `str.parse`, it might fail or succeed depending on implementation, but contract says "no whitespace". Must explicitly reject trailing/leading whitespace to match C's strict `*text` and `*end` checks. |
| `prog + 0` | `invalid\n` | Second arg `"+"`: `end == text` in C (no digits parsed). Fails. |
| `prog - 0` | `invalid\n` | Same as above. |

**Verification Properties**:
1.  **Helper Independence**: `fmt_long_decimal` must be callable with any `i32` and `u8` by the verifier. It must not panic on out-of-bounds inputs but return `None`.
2.  **CLI Strictness**: The CLI parser must reject whitespace, trailing characters, and non-integers strictly to match C's `parse_arg`.
3.  **Mode Repair**: Mode 1 behavior in Rust is *defined* (returns correct i64 sum), unlike the C source which has UB. Tests must confirm mode 0 and 1 produce identical results for the same value.
