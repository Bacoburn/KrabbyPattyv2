## Rust interface

The crate root must expose the following public signature:

```rust
pub fn div_zero_normalize(value: i32, mode: u8) -> Option<i32>
```

**Caller Responsibilities:**
1.  **`main` (CLI Entry)**:
    *   Parse `argc/argv`. Ensure exactly two arguments exist.
    *   Parse argument strings into integers using the logic described in "Observable behavior".
    *   Call `div_zero_normalize(value, mode)`.
    *   Branch on the `Option<i32>` result to print `Some` value or `division error`.
2.  **`div_zero_normalize`**:
    *   Performs validation of `value` range (`-99..=99`) and `mode` validity (`0` or `1`).
    *   Computes the normalized result if valid.
    *   Returns `None` for invalid inputs or mode 1.

Parsing, CLI argument handling, and output formatting belong in `main`. The computation and specific repair logic belong entirely within `div_zero_normalize`.

## Observable behavior

**Input Consumption:**
*   **Source**: Command-line arguments `argv[1]` and `argv[2]`.
*   **Format**: Base-10 integers with optional leading `+` or `-`. No whitespace allowed inside the number.
*   **Delimiters/Termination**: The string must end immediately after the last digit (`'\0'`). Any trailing characters cause validation failure.
*   **Argument Count**: Exactly 2 arguments required (`argc == 3`).

**Validation Logic (Mirroring C `parse_arg`):**
1.  **First Character Check**: Must be `'+'`, `'-'`, or between `'0'` and `'9'`. If not, fail.
2.  **Parsing**: Use `str::parse::<i32>()` or equivalent manual parsing that respects base 10.
3.  **Range Check**:
    *   Argument 1 (`value`): Must be in `-99..=99`.
    *   Argument 2 (`mode`): Must be in `0..=1`.
4.  **Trailing Data**: If the parser does not consume the entire string, fail.

**Output Behavior:**
*   **Success (`Some(val)`)**: Print `<val>\n` to stdout. Exit status 0. Empty stderr.
*   **Mode 1 (Valid Input, Logic Error)**: `div_zero_normalize` returns `None`. Main prints `division error\n` to stdout. Exit status 0. Empty stderr.
*   **Invalid Input**: Print `invalid\n` to stdout. Exit status 0. Empty stderr.

**Repaired Undefined Behavior:**
The C source performs `(6 * value) / (high - low)` in mode 1. Since `high = low`, the denominator is 0, causing Division by Zero (UB).
*   **Rust Repair**: For `mode == 1`, return `None`. This is the defined "repair" in the contract.

## Step-by-step implementation

1.  **Define `div_zero_normalize`**:
    *   Input: `value: i32`, `mode: u8`.
    *   **Guard Check 1 (Value Range)**: Check if `value < -99 || value > 99`. If true, return `None`.
    *   **Guard Check 2 (Mode Validity)**: Check if `mode != 0 && mode != 1`. If true, return `None`.
    *   **Branch on Mode**:
        *   **If `mode == 1`**: Return `None`. This implements the repair for the C UB path.
        *   **If `mode == 0`**: Proceed to computation.

2.  **Compute Result (Mode 0)**:
    *   Calculate numerator: `6_i32.checked_mul(value)`. If this overflows, return `None` (though with `value` in `-99..=99`, `6*99=594` fits in i32, so overflow is theoretically impossible here, but `checked_mul` is safer practice for general contracts).
    *   Calculate denominator base: `value.abs() + 1`.
        *   Note: `value.abs()` returns `u32` or `i32` depending on implementation. Since `value` is `i32`, `value.abs()` might panic on `i32::MIN`, but our range is restricted to `-99..=99`, so `abs()` is safe.
        *   Add 1: `(value.abs() as i32) + 1`. This is always $\ge 1$.
    *   Perform division: Use `checked_div` on the numerator and the denominator.
        *   Let `num = 6_i32.checked_mul(value).expect("overflow impossible in range")`.
        *   Let `denom = value.abs() as i32 + 1`.
        *   `let res = num.checked_div(denom);`
    *   If `res.is_some()`, return `Some(res.unwrap())`.

3.  **Implement `main`**:
    *   Check `std::env::args().count() != 3`. If false, print `"invalid"`, exit 0.
    *   Get arguments: `args.nth(1)` and `args.nth(2)`. Handle panics gracefully (unwrap or handle missing).
    *   **Parse Value**:
        *   Read string `s1`.
        *   Validate first char: `s1.as_bytes()[0]` must be `'+'`, `'-'`, or in `'0'..='9'`. If not, fail.
        *   Parse `i32::from_str_radix(s1, 10)`. Check for error.
        *   Check range `-99..=99`. If out of bounds, fail.
    *   **Parse Mode**:
        *   Read string `s2`.
        *   Validate first char similarly.
        *   Parse `u32::from_str_radix(s2, 10)` (or `i32` then cast). Check error.
        *   Check range `0..=1`. If out of bounds, fail.
    *   **Call Helper**: `match div_zero_normalize(value, mode as u8) { ... }`
    *   **Output**:
        *   `Some(v)` -> `println!("{}", v);`
        *   `None` -> `println!("division error");`

4.  **Error Handling for "invalid"**:
    *   Create a helper or local logic block that returns `Result<(), ()>` (where `()` represents invalid input). If parsing or range checks fail, return `Err(())`.
    *   In `main`, if `Err(())`, print `"invalid"` and exit.

## Rust ownership and safety decisions

*   **Pointers/Borrows**: No raw pointers or unsafe blocks are needed. The C code uses `char *` for string parsing; Rust uses `&str` from `std::env::args()`.
*   **Allocations**: `std::env::args()` owns the strings. We borrow them as `&str`.
*   **Safety Types**:
    *   Use `i32` for values to match C `int32_t` and allow negative inputs.
    *   Use `u8` for mode to match contract signature, but parse internally as `u32` or `i64` to leverage robust parsing libraries, then cast down after validation.
*   **Signed Conversions**:
    *   `value.abs()` on `i32` returns `i32` (or panics on `MIN`). Since we validate range `-99..=99`, `abs()` is safe.
    *   Cast `abs()` result to `i32` explicitly if needed for arithmetic context, though it usually remains `i32`.
*   **Checked Arithmetic**:
    *   Use `checked_mul` for `6 * value` to adhere to the "use checked_div" spirit and safety best practices, preventing unexpected overflow in other potential uses.
    *   Use `checked_div` for the final division step.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0, Positive Value**:
    *   Input: `10 0`
    *   Logic: `60 / (10 + 1) = 60 / 11 = 5`.
    *   Output: `5`
    *   Branch: Computation path.

2.  **Valid Mode 0, Negative Value**:
    *   Input: `-10 0`
    *   Logic: `-60 / (10 + 1) = -60 / 11 = -5`.
    *   Output: `-5`
    *   Branch: Computation path.

3.  **Valid Mode 0, Zero Value**:
    *   Input: `0 0`
    *   Logic: `0 / (0 + 1) = 0 / 1 = 0`.
    *   Output: `0`
    *   Branch: Computation path.

4.  **Valid Mode 1 (Repair Case)**:
    *   Input: `50 1`
    *   Logic: Guard passes, mode check hits `mode == 1`, returns `None`.
    *   Output: `division error`
    *   Branch: Repair path for C UB.

5.  **Invalid Value Range (Upper)**:
    *   Input: `100 0`
    *   Logic: Guard fails (`value > 99`). Returns `None`.
    *   Output: `division error` (if called directly) or `invalid` (if in CLI before calling helper).
    *   *Note*: The contract says "Print `invalid` ... for malformed or out-of-range arguments." The helper returns `None` for invalid inputs. `main` must distinguish between "Helper returned None because of mode 1" and "Helper returned None because of input error"?
    *   *Correction based on Contract*: The contract states: "For a valid argument pair whose helper returns `None`, print `division error`". This implies the validation range check is part of the "validity" of the *helper* or *input*?
    *   Let's re-read carefully: "Validate ... value range and supported mode in main." -> If range/mode invalid, print `invalid`.
    *   "For a valid argument pair whose helper returns None, print `division error`".
    *   So, if `value=100`, it is invalid. Print `invalid`.
    *   If `value=50, mode=1`, it is valid input. Helper returns `None`. Print `division error`.

6.  **Invalid Mode**:
    *   Input: `50 2`
    *   Logic: Guard fails (`mode != 1`). Return `None`.
    *   CLI Behavior: Validate mode range `0..=1` in `main`. Since 2 is out of bounds, print `invalid`.

7.  **Boundary Values**:
    *   Input: `99 0` -> `Some((6*99)/(99+1)) = Some(594/100) = Some(5)`.
    *   Input: `-99 0` -> `Some(-5)`.
    *   Input: `98 0` -> `Some((6*98)/99) = Some(588/99) = Some(5)`.

8.  **Malformed Input**:
    *   Input: `abc 0` -> Parse fails first char check. Print `invalid`.
    *   Input: `10 10` -> Mode out of range in CLI validation. Print `invalid`.
    *   Input: `10` -> Arg count != 3. Print `invalid`.

**Verification Properties:**
*   Ensure `div_zero_normalize` returns `None` for all inputs outside `-99..=99` or invalid modes.
*   Ensure `div_zero_normalize` returns `None` exactly when `mode == 1`.
*   Ensure the arithmetic result matches C's `(6 * value) / (abs(value) + 1)` truncated toward zero for Mode 0.
*   Ensure CLI correctly distinguishes between "invalid input" (`invalid`) and "valid input resulting in error state" (`division error`).
