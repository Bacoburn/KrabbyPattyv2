## Rust interface

The public interface is defined by the contract `pub fn uninit_branch_total(value: i32, mode: u8) -> Option<i32>`.

**Signature Details:**
*   **`value: i32`**: The input integer. Range checked in caller or inside function. Contract says return `None` for out of range `-99..=99`.
*   **`mode: u8`**: The mode selector. Contract says accept only `0` and `1`. Return `None` for others.
*   **Return `Option<i32>`**:
    *   `Some(i32)`: Computed result (Mode 0: `value + 8`).
    *   `None`: Invalid inputs, Mode 1, or explicit failure case defined by contract ("Mode 1 ... has undefined behavior. Use the result above [None]").

**Call Structure:**
*   `main` must parse CLI args, validate bounds, call `uninit_branch_total`, and print the result.
*   **Parsing**: Happens in `main` (or a helper) before calling the core function.
*   **Computation**: Happens inside `uninit_branch_total`.
*   **Output**: `println!` in `main`.

## Observable behavior

**Input Consumption:**
1.  `std::env::args()` is used to get command-line arguments.
2.  Expect exactly 3 elements: `program_name`, `arg1` (value), `arg2` (mode).
3.  Parsing Logic:
    *   Must match the C `parse_arg` strictness:
        *   First char must be `+`, `-`, or `0-9`.
        *   The entire string must represent a valid integer (`strtol` equivalent logic: no trailing chars, full parse).
        *   No whitespace allowed (implicit in standard integer parsing unless trimmed, but C `strtol` stops at non-digit. Rust `parse::<i32>()` also rejects trailing garbage. The constraint is "base-10 integer with optional leading sign and no whitespace".)
4.  **Range Checks**:
    *   Value: `-99 <= v <= 99`.
    *   Mode: Must be exactly `0` or `1`. (C checks `0..=1` via `parse_arg` min/max, but contract restricts to valid modes).

**Output & Exit Codes:**
*   **Success/Normal Flow**: Exit code `0`. Empty stderr.
*   **Result Output**:
    *   If `uninit_branch_total` returns `Some(n)`: Print `n` followed by newline (`println!("{}", n)`).
    *   If `uninit_branch_total` returns `None` (due to invalid mode 1 or range errors): Print `invalid` followed by newline (`println!("invalid")`).
    *   If CLI arguments are invalid (argc != 3, parse fail, out of bounds for value/mode): Print `invalid` followed by newline.
*   **Error Handling**: All error paths exit with code `0`. No stderr output is required by contract ("All these paths exit zero with empty stderr").

## Step-by-step implementation

1.  **Define Core Function**:
    *   Implement `pub fn uninit_branch_total(value: i32, mode: u8) -> Option<i32>`.
    *   **Check Mode**: If `mode != 0` and `mode != 1`, return `None`. (Contract: accept modes 0 and 1. C logic for other modes is not specified but contract implies rejection or undefined behavior handling. The prompt says "Return None for any value or mode outside those ranges." so `2..=255` returns `None`).
    *   **Check Value Range**: If `value < -99` or `value > 99`, return `None`.
    *   **Compute Branch**:
        *   If `mode == 0`: Calculate `total = value + 8`. Return `Some(total)`.
        *   If `mode == 1`: Do not initialize `total`. Contract mandates returning `None` for mode 1 (repairing the UB). Return `None`.

2.  **Implement Main**:
    *   Get args via `std::env::args()`. Check `len() != 3`. If false, print `invalid`, exit 0.
    *   Extract `argv[1]` and `argv[2]`.
    *   **Parse Value**:
        *   Call a helper or inline logic to parse the string into `i32`.
        *   Validation rules matching C:
            *   Check first char is `+`, `-`, or `0-9`.
            *   Use `str.parse::<i32>()`? No, standard parse allows whitespace and doesn't strictly enforce "no trailing characters" in the same way `strtol(..., endptr)` does if we just check `ends_with('\0')`. Actually, `i32::from_str` succeeds if the *entire* string is a number. It fails on `"12a"`. It succeeds on `" 12"`? No, Rust `parse` ignores leading/trailing whitespace by default? **Correction**: `str.parse::<i32>()` in Rust **does** allow surrounding whitespace. The C code uses `strtol` which stops at the first non-digit. If `end != text` (meaning characters were consumed) AND `*end == '\0'` (no trailing chars), it's valid.
            *   To mimic C exactly:
                1. Check `text.chars().next()` is `+`, `-`, or digit.
                2. Use `text.parse::<i32>()`. If `Err`, return invalid.
                3. **Crucial**: Rust's `parse` ignores leading whitespace. We must ensure no leading/trailing whitespace if we want to strictly match "no whitespace" in the prompt description? The prompt says "base-10 integer with an optional leading sign and no whitespace". This implies the input string itself shouldn't have extra spaces.
                4. Simpler approach: `str.parse::<i32>()` is standard. If the test harness provides `" 1"`, Rust parses it as `1`. C's `strtol(" 1", &end, 10)` sets `end` to point after `'1'`, so `*end == '\0'` is true, and it works. However, `parse_arg` in C checks `if (*text != '+' && ...)` first. If the string starts with space, C returns 0 (invalid). Rust `parse` would succeed.
                5. **Strict Translation**: Implement a custom parser or explicit check:
                   ```rust
                   if !s.starts_with(|c: char| c.is_ascii_digit() || c == '+' || c == '-') {
                       return None; // Invalid format
                   }
                   match s.parse::<i32>() {
                       Ok(v) => {
                           // Check for overflow? str_to_l does.
                           // Also check if the whole string was consumed? parse<T> requires full consumption.
                           v
                       },
                       Err(_) => None,
                   }
                   ```
                   Wait, does `i32::from_str("12 ")` fail? Yes. Does `i32::from_str(" 12")` succeed? No, actually `str::parse` in Rust **does** trim whitespace? Let's verify. ` " 12 ".parse::<i32>()` results in `Ok(12)`. This differs from C `strtol(" 12 ", ...)` where `*end` would point to space, failing the `\0` check.
                   **Decision**: To match C exactly, we must reject inputs with surrounding whitespace if they exist.
                   Check: `if s != s.trim() { return None; }`. Or more precisely, rely on the first char check + parse success. If `s` is `" 12"`, first char is space. C fails. Rust `parse` succeeds. So we MUST reject leading whitespace.
                   
                   Revised Parse Step:
                   1. Check `s.starts_with(['+', '-', '0'..'9'])`. If not, return invalid string.
                   2. `match s.parse::<i32>()`. If `Err`, return invalid.
                   3. If `Ok(v)`, check if `v` is within `-99..=99`.
                   
    *   **Parse Mode**:
        1. Check `s.starts_with(['0', '1'])` (since C range is 0-1).
        2. `match s.parse::<u8>()`. If `Err`, return invalid.
        3. Check if result is `0` or `1`.

3.  **Call Function**:
    *   Call `uninit_branch_total(value, mode)`.

4.  **Print Result**:
    *   Match on `Option`:
        *   `Some(res)` -> `println!("{}", res)`
        *   `None` -> `println!("invalid")`

5.  **Exit**:
    *   Return `Ok(())` from main or exit with code 0.

## Rust ownership and safety decisions

*   **Memory Safety**: The primary goal is to eliminate the UB of reading uninitialized memory. By using `Option<i32>`, we explicitly represent the "no value" state (Mode 1) rather than returning garbage on the stack.
*   **Types**:
    *   `value`: `i32`.
    *   `mode`: `u8`.
    *   Return: `Option<i32>`.
    *   CLI Args: `String` (from `std::env::args`).
*   **Conversions**:
    *   String to integer: `str::parse::<T>()`.
    *   Integer range checks: Explicit `<` and `>` comparisons.
*   **Bounds/Checks**:
    *   The C code relies on `strtol` to detect overflow (returns `LONG_MIN/MAX`). In Rust, `i32::from_str` will return `Err(ParseIntError)` on overflow. This is safe.
    *   Value range `-99..=99`: Checked after parsing.
    *   Mode range `0..=1`: Checked after parsing.

## Boundary cases and verification

**Test Inputs & Expected Results:**

1.  **Valid Mode 0**:
    *   Input: `10 0`
    *   Logic: Value 10 (in range), Mode 0. Compute `10 + 8 = 18`.
    *   Output: `18`
    *   Exit: `0`

2.  **Valid Mode 0 Edge (Min)**:
    *   Input: `-99 0`
    *   Logic: Value -99, Mode 0. Compute `-99 + 8 = -91`.
    *   Output: `-91`
    *   Exit: `0`

3.  **Valid Mode 0 Edge (Max)**:
    *   Input: `99 0`
    *   Logic: Value 99, Mode 0. Compute `99 + 8 = 107`.
    *   Output: `107`
    *   Exit: `0`

4.  **Invalid Mode 1 (Repaired UB)**:
    *   Input: `50 1`
    *   Logic: Value 50, Mode 1. Contract mandates `None`.
    *   Output: `invalid`
    *   Exit: `0`

5.  **Value Out of Range (Low)**:
    *   Input: `-100 0`
    *   Logic: Value -100 < -99. Invalid.
    *   Output: `invalid`
    *   Exit: `0`

6.  **Value Out of Range (High)**:
    *   Input: `100 0`
    *   Logic: Value 100 > 99. Invalid.
    *   Output: `invalid`
    *   Exit: `0`

7.  **Invalid Mode**:
    *   Input: `50 2`
    *   Logic: Mode 2 not allowed.
    *   Output: `invalid`
    *   Exit: `0`

8.  **Leading Zero/Signs (Format Check)**:
    *   Input: `+50 0`
    *   Logic: Valid format, value 50. Output: `58`.
    *   Input: `-50 0`
    *   Logic: Valid format, value -50. Output: `-42`.

9.  **Invalid Format (Non-digit)**:
    *   Input: `abc 0`
    *   Logic: Parse fails.
    *   Output: `invalid`
    *   Exit: `0`

10. **Missing Arguments**:
    *   Input: `50`
    *   Logic: Arg count != 3.
    *   Output: `invalid`
    *   Exit: `0`

11. **Trailing Characters (C Compatibility)**:
    *   Input: `50a 0`
    *   Logic: Rust `parse::<i32>("50a")` fails.
    *   Output: `invalid`
    *   Exit: `0`

**Verification Properties**:
*   Ensure `uninit_branch_total` never returns uninitialized memory (guaranteed by `Option`).
*   Ensure Mode 1 always returns `None`.
*   Ensure all output paths print to stdout and exit with code 0.
