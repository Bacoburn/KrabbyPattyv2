## Rust interface

The crate root must expose exactly one public function:

```rust
pub fn div_zero_bucket_width(value: i32, mode: u8) -> Option<i32>
```

**Callers:**
*   `main` in the binary crate must call this helper after validating CLI arguments.
*   The verifier (Kani/harness) may call this function directly with arbitrary `i32` and `u8` values. Do not add CLI-specific logic inside the helper.

**Responsibility Split:**
*   **Validation:** Performed in `main` before calling the helper (range checks, mode validity). The helper itself must also return `None` for invalid inputs (`!(-99..=99)` or `mode != 0 && mode != 1`) to satisfy the contract for verifier usage.
*   **Computation:** Performed inside `div_zero_bucket_width`.
*   **Input Parsing:** Performed in `main` using `std::str::FromStr` or manual parsing logic, strictly enforcing the "no whitespace" and "base-10" rules defined by the C `parse_arg`.
*   **Output:** Performed in `main` to stdout.

## Observable behavior

**Input Consumption:**
*   The program reads exactly two command-line arguments: `argv[1]` (VALUE) and `argv[2] (MODE).
*   `argc` must be exactly 3. If `argc != 3`, print `invalid\n`.
*   Each argument is parsed as a signed base-10 integer.
    *   **Syntax:** Optional leading `+` or `-`. Followed by one or more digits `0-9`. No whitespace allowed before, between, or after digits (except trailing newline in file input, but argv strings don't contain it). Trailing characters other than null terminator are invalid.
    *   **VALUE Limits:** Must be within `[-99, 99]`.
    *   **MODE Limits:** Must be within `[0, 1]`.

**Output Rules:**
*   **Success (Valid Input + Valid Result):** Print the calculated `i32` value followed by `\n`. Exit code `0`.
*   **Helper Returns `None`:** This happens if:
    1.  `mode == 1` (Contract repair for UB).
    2.  Value is outside `[-99, 99]` inside the helper (though main also validates this).
    3.  Derived width causes division issues (specifically mode 0 with span logic leading to zero divisor in C, but here the contract specifies returning `None` for mode 1 and computed results for mode 0). Note: The contract says "Calculate the derived width first and use `checked_div`". In Mode 0, `span=192`, `bucket_width = 192/64 = 3`. This is safe.
*   **Invalid Input (Syntax, Range, argc):** Print `invalid\n`. Exit code `0`.

**Exit Status:**
*   Always `0`. No non-zero exit codes defined.

**Stderr:**
*   Must remain empty. Do not log errors to stderr.

## Step-by-step implementation

1.  **Implement `div_zero_bucket_width(value: i32, mode: u8) -> Option<i32>`**:
    *   **Guard Clause 1:** If `value` is outside `-99..=99`, return `None`.
    *   **Guard Clause 2:** If `mode != 0` and `mode != 1`, return `None`.
    *   **Mode 1 Branch:** If `mode == 1`, return `None`. (This implements the repaired UB behavior from C).
    *   **Mode 0 Computation:**
        *   Calculate `span`: `let span = 192i32;`
        *   Calculate `bucket_width`: `let bucket_width: i32 = span / 64;` (Result is exactly 3).
        *   Calculate `abs_value`: `let abs_val = value.wrapping_abs();` or use `if value == i32::MIN { ... } else { value.abs() }`. Given range `-99..=99`, `value.abs()` is safe and cannot overflow.
        *   **Final Division:** Perform the division using `checked_div` as per contract: `abs_val.checked_div(bucket_width)`.
            *   Since `bucket_width` is 3, this will rarely fail for valid `i32`s except if `abs_val` was `i32::MIN` (impossible here due to range) or division by zero (impossible here).
            *   However, the contract explicitly mandates using `checked_div`.
        *   Return the result of `checked_div` as `Option<i32>`.

2.  **Implement `main()` in `src/main.rs`**:
    *   **Argument Count Check:**
        *   Retrieve `std::env::args()`.
        *   Check if `.count() == 3`. If not, print `invalid\n` and exit(0).
        *   *Note:* `args().nth(1)` and `.nth(2)` are the raw strings.

    *   **Parse VALUE (`argv[1]`):**
        *   Get string `s_val = args.nth(1)`.
        *   Validate syntax manually or use `s_val.parse::<i32>()`? The C code uses `strtol` which rejects whitespace inside the number but allows leading `+`/`-`. `i32::from_str` generally follows standard rules. However, to strictly match "no whitespace" and specific bounds, manual parsing or strict validation is safer against edge cases like `" 1"` or `"1 "`.
        *   **Detailed Validation:**
            *   Check if string starts with `+` or `-`. If so, remove it for digit checking.
            *   Check if remaining chars are all digits. If not, return `invalid`.
            *   Parse to `i32`. If parse fails (overflow), return `invalid`.
            *   Check if parsed value is in `-99..=99`. If not, return `invalid`.

    *   **Parse MODE (`argv[2]`):**
        *   Get string `s_mode = args.nth(2)`.
        *   Validate syntax: Optional `+`/`-`, digits only.
        *   Parse to `u8` (or `i32` then cast). If parse fails or out of range `0..=1`, return `invalid`.
        *   Specifically, check if value is 0 or 1.

    *   **Call Helper:**
        *   Let `res = div_zero_bucket_width(value, mode)`.

    *   **Output Result:**
        *   If `res` is `Some(v)`: print `"{v}\n"`.
        *   If `res` is `None`: print `"division error\n"`.
        *   Exit with code `0`.

## Rust ownership and safety decisions

*   **Input Storage:** Arguments are borrowed from the `Vec<String>` returned by `std::env::args()`. No manual allocation needed.
*   **Integer Arithmetic:**
    *   Use `i32` throughout for value.
    *   Use `u8` for mode.
    *   `value.abs()` is safe because the valid range `-99..=99` does not include `i32::MIN`.
    *   `span / 64` is a constant division, no overflow risk.
    *   **Checked Division:** The contract requires using `checked_div` for the final step. This prevents panic on division by zero (even though mathematically impossible here with `bucket_width=3`) and handles potential future changes or verifier edge cases robustly.
*   **Bounds Checking:**
    *   Range checks `-99..=99` and `mode in [0,1]` are explicit `if` guards before calling helper or inside helper.
    *   Input parsing must reject non-numeric characters explicitly to mimic C's `strtol` behavior where `end != text` implies at least one digit was parsed, and `*end == '\0'` implies no trailing garbage.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0, Positive Value:**
    *   Input: `"50 0"`
    *   Logic: `span=192`, `bw=3`, `abs(50)=50`. `50 / 3 = 16`.
    *   Output: `"16\n"`
    *   Branch: Mode 0, successful division.

2.  **Valid Mode 0, Negative Value:**
    *   Input: `"-50 0"`
    *   Logic: `abs(-50)=50`. `50 / 3 = 16`.
    *   Output: `"16\n"`

3.  **Valid Mode 1 (UB Repair):**
    *   Input: `"50 1"`
    *   Logic: Guard clause in helper returns `None`.
    *   Output: `"division error\n"`

4.  **Boundary Value 99:**
    *   Input: `"99 0"`
    *   Logic: `abs(99)=99`. `99 / 3 = 33`.
    *   Output: `"33\n"`

5.  **Boundary Value -99:**
    *   Input: `"-99 0"`
    *   Output: `"33\n"`

6.  **Out of Range Value (Too High):**
    *   Input: `"100 0"`
    *   Logic: Fails range check in helper (or main). Helper returns `None` or main prints `invalid`. Contract says "Validate... in main". So main prints `"invalid\n"`.

7.  **Invalid Mode (2):**
    *   Input: `"50 2"`
    *   Logic: Fails range check for mode. Main prints `"invalid\n"`.

8.  **Malformed Syntax:**
    *   Input: `"abc 0"` or `"50 a"`
    *   Logic: Parse fails. Main prints `"invalid\n"`.

9.  **Trailing Data:**
    *   Input: `"50 1x"`
    *   Logic: `strtol` equivalent check detects trailing non-null. Main prints `"invalid\n"`.

10. **Empty Arguments:**
    *   Input: `" 0"` (empty string for value)
    *   Logic: Parse fails or returns 0? C `strtol` on empty string sets end to start, returns 0 but indicates failure if `end == text`. Our parser must check length > 0. Main prints `"invalid\n"`.

11. **Argc Mismatch:**
    *   Input: `"50"`
    *   Logic: `argc != 3`. Main prints `"invalid\n"`.
