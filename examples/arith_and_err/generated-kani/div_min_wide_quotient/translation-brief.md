## Rust interface

The crate must expose exactly one public function at the root:

```rust
pub fn div_min_wide_quotient(value: i32, mode: u8) -> Option<i64>
```

**Caller Responsibilities:**
1.  **`main`**: Parses CLI arguments (`argv[1]`, `argv[2]`). Validates ranges `-99..=99` for value and `0..=1` for mode. Calls the helper. Maps return values to output strings (`Some(i)` -> print integer; `None` -> print "division error").
2.  **Helper (`div_min_wide_quotient`)**: Performs validation again. Applies logic based on `mode`. Returns `Option<i64>`.

**Internal Structure:**
*   **Parsing**: Handled in `main`. The helper receives pre-validated integers if called directly by Kani or a verifier, but must still guard against invalid internal states (though the contract implies the signature accepts full `i32`/`u8`, the *contract* says "return `None` for any value outside -99..=99 or mode other than 0 or 1").
*   **Computation**: Handled inside the helper.
*   **Synchronization**: None required (single-threaded, pure function).
*   **Output**: Handled in `main`.

## Observable behavior

**Input Consumption:**
*   `main` reads exactly two command-line arguments: `VALUE` and `MODE`.
*   **Syntax**: Base-10 integers. Optional leading `+` or `-`. No whitespace inside.
*   **Limits**:
    *   `VALUE`: Must parse to integer in `-99..=99`.
    *   `MODE`: Must parse to integer in `0..=1`.
*   **Error Conditions (CLI)**:
    *   Argument count != 3.
    *   Syntax error (non-digit, unexpected end of string).
    *   Value out of range (`<-99`, `>99`, or `mode < 0`, `> 1`).
    *   **Output**: `invalid\n` to stdout. Exit status 0.

**Helper Behavior (`div_min_wide_quotient`):**
*   **Guard**: If `value` is not in `-99..=99` OR `mode` is not `0` or `1`, return `None`.
*   **Mode 0**:
    *   Compute `i64::from(value) / 2_i64`.
    *   Return `Some(result)`.
    *   Note: Since `value` is in `-99..=99`, this division is safe and exact for even numbers, or truncated for odd. No overflow possible.
*   **Mode 1**:
    *   Contract-defined repair: Return `Some(2_147_483_648)`.
    *   (C code has UB here: `INT32_MIN / -1` overflows signed 32-bit int).

**Output Mapping:**
*   If CLI args invalid: Print `invalid\n` to stdout. Exit 0.
*   If CLI args valid but helper returns `None`: Print `division error\n` to stdout. Exit 0.
*   If helper returns `Some(v)`: Print `{v}\n` to stdout. Exit 0.
*   **Stderr**: Always empty.

## Step-by-step implementation

1.  **Implement `div_min_wide_quotient`**:
    *   Inputs: `value: i32`, `mode: u8`.
    *   **Validation Check**:
        ```rust
        if value < -99 || value > 99 || mode != 0 && mode != 1 {
            return None;
        }
        ```
    *   **Branching**:
        *   If `mode == 0`:
            ```rust
            let widened_value: i64 = i64::from(value);
            let result = widened_value / 2;
            Some(result)
            ```
        *   If `mode == 1`:
            ```rust
            // Contract repair for UB path
            Some(2_147_483_648_i64)
            ```

2.  **Implement `main`**:
    *   Check `env::args().count()`. If not exactly 3 (including program name), print `"invalid\n"` and exit 0.
    *   Parse `argv[1]` as `i32`. Use `parse::<i32>()`. Handle `Err` -> print `"invalid\n"`, exit 0.
    *   Parse `argv[2]` as `u8` (or `i64` then cast, but `u8` is safer for mode). Note: CLI input might be negative or large, so parse as `i64` first to check range `-99..=99` and `0..=1`.
    *   **Validation**:
        ```rust
        if value < -99 || value > 99 {
            println!("invalid");
            return;
        }
        if mode != 0 && mode != 1 {
            println!("invalid");
            return;
        }
        ```
    *   **Call Helper**: `let result = div_min_wide_quotient(value, mode);`
    *   **Output**:
        ```rust
        match result {
            Some(v) => println!("{}", v),
            None => println!("division error"),
        }
        ```
    *   Exit 0.

## Rust ownership and safety decisions

*   **No Pointers/Borrows**: The helper is pure stateless computation. No `unsafe`, raw pointers, or manual memory management required.
*   **Type Conversions**:
    *   `i32` to `i64`: Use `i64::from(value)`. This is safe because the value is validated within a small range before this step in Mode 0 logic (or simply valid i32 always fits in i64).
    *   Parsing: Use `str::parse()`. It handles base-10 and sign correctly.
*   **Overflow/Safety**:
    *   The C code's UB (`INT32_MIN / -1`) is avoided by the contract's explicit return value for Mode 1.
    *   Division by zero: Denominator is hardcoded to `2` (Mode 0) or handled via contract repair (Mode 1). No runtime division by zero risk in Rust helper given the guard logic.
*   **Validation Order**:
    *   In the helper: Guard first, then compute. This ensures invalid inputs return `None` without attempting any arithmetic.
    *   In `main`: Validate ranges explicitly before calling helper to distinguish "invalid input" from "helper returned None due to internal logic" (though here they overlap, the output string differs).

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0, Positive Even**:
    *   Input: `4 0`
    *   Helper: `Some(2)`
    *   Output: `2\n`
    *   Branch: Value range ok, mode 0, widening, division.

2.  **Valid Mode 0, Negative Odd**:
    *   Input: `-5 0`
    *   Helper: `Some(-2)` (Truncation towards zero)
    *   Output: `-2\n`
    *   Branch: Value range ok, mode 0.

3.  **Valid Mode 1 (Repair)**:
    *   Input: `50 1`
    *   Helper: `Some(2_147_483_648)`
    *   Output: `2147483648\n`
    *   Branch: Mode 1 contract repair.

4.  **Mode 0 Edge Values**:
    *   Input: `-99 0` -> `Some(-49)`
    *   Input: `99 0` -> `Some(49)`
    *   Input: `-100 0` -> "invalid\n" (Out of range)

5.  **Mode Edge Values**:
    *   Input: `50 -1` -> "invalid\n"
    *   Input: `50 2` -> "invalid\n"

6.  **Helper Direct Validation**:
    *   Call `div_min_wide_quotient(100, 0)` -> `None` (Value out of range).
    *   Call `div_min_wide_quotiment(50, 2)` -> `None` (Mode out of range).

7.  **CLI Invalid**:
    *   Input: `abc 0` -> "invalid\n"
    *   Input: `50 10` -> "invalid\n"
    *   Input: `50` -> "invalid\n" (Arg count)

**Properties to Check:**
*   Helper returns `None` for all values `< -99` or `> 99`.
*   Helper returns `None` for modes other than 0 or 1.
*   Mode 0 result is consistent with `i64::from(value) / 2`.
*   Mode 1 result is exactly `2_147_483_648`.
*   CLI output matches specification exactly (strings and newlines).
