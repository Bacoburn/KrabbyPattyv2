## Rust interface

**Public Signature:**
```rust
pub fn conv_float_precision(value: i32, mode: u8) -> Option<i32>
```

**Call Structure:**
*   `main` (or equivalent entry point) parses CLI arguments.
*   On success, calls `conv_float_precision`.
*   **Validation Guard**: Inside `conv_float_precision`, strictly enforce `value` in `-99..=99` and `mode` in `{0, 1}` before any computation. Return `None` if these guards fail.
*   **Output Logic**:
    *   If parsing fails: Print `invalid\n`.
    *   If helper returns `Some(v)`: Print `"{v}\n"`.
    *   If helper returns `None` (valid parse but invalid guard): Print `invalid conversion\n`.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   **Argument 1 (`VALUE`)**: Base-10 integer, optional leading `+` or `-`, no whitespace. Range: `-99` to `99`.
*   **Argument 2 (`MODE`)**: Base-10 integer, optional leading `+` or `-`, no whitespace. Range: `0` to `1`.
*   **Validation Failures**:
    *   Wrong argument count (`argc != 3`).
    *   Non-digit characters (except sign) at start.
    *   Extra characters after the number (trailing non-NUL).
    *   Value out of specified range.
    *   Result: Print `invalid\n` to stdout, exit `0`. Empty `stderr`.

**Computation & Output:**
*   **Mode 0**: Returns `Some(value)`. Output: `"{value}\n"`.
*   **Mode 1**: Computes `16_777_217 + 2 * value.abs()`. Output: `"{result}\n"`.
    *   *Note*: The contract explicitly defines this integer arithmetic path, ignoring the float truncation described in the C comment. We implement the integer logic as defined by the Rust signature's contract.
*   **Helper Returns `None`**: This occurs if `main` passes a value/mode that is syntactically valid but outside the helper's internal guard (e.g., if the verifier calls with `value=100`). Output: `invalid conversion\n`.

## Step-by-step implementation

1.  **Argument Count Check**:
    *   Verify `args.len() == 3`. If not, print `invalid\n` and exit 0.

2.  **Parse `VALUE` (argv[1])**:
    *   Check for optional sign (`+` or `-`). Note: `i32::from_str_radix` handles signs but `parse_arg` in C checks the first char specifically. To match C behavior exactly regarding invalid prefixes, check if the string is empty or starts with an invalid char (not digit, not `+`, not `-`).
    *   Use `<str>::parse::<i32>()`.
    *   **Bounds Check**: Ensure parsed `value` is in `-99..=99`.
    *   If parse fails or out of bounds: Print `invalid\n`, exit 0.

3.  **Parse `MODE` (argv[2])**:
    *   Same parsing logic as Value.
    *   **Bounds Check**: Ensure parsed `mode` is in `0..=1`.
    *   If parse fails or out of bounds: Print `invalid\n`, exit 0.

4.  **Call Helper**:
    *   Call `conv_float_precision(value, mode)`.

5.  **Handle Result**:
    *   If `Some(res)`: Print `{res}\n` to stdout.
    *   If `None`: Print `invalid conversion\n` to stdout.

6.  **Exit**:
    *   Exit with status `0`.

**Helper Implementation Details (`conv_float_precision`)**:
1.  **Guard Check**:
    *   If `value < -99 || value > 99`, return `None`.
    *   If `mode != 0 && mode != 1`, return `None`.
2.  **Computation**:
    *   If `mode == 0`: Return `Some(value)`.
    *   If `mode == 1`:
        *   Calculate `abs_value = value.wrapping_abs()` (or standard `abs` since range is small).
        *   Calculate `result = 16_777_217 + 2 * abs_value`.
        *   *Overflow Check*: Since max `abs_value` is 99, `2*99 = 198`. `16_777_217 + 198` fits comfortably in `i32`. No overflow risk.
        *   Return `Some(result)`.

## Rust ownership and safety decisions

**Types and Conversions:**
*   Use `i32` for all integer storage to preserve exact identifier values as required.
*   Use `u8` for `mode` in the public API, but cast to `i32` or `usize` internally if needed for comparisons (though direct comparison with `0` and `1` is fine for `u8`).
*   **Parsing**: Prefer `<str>::parse::<i32>()` over manual byte iteration. It handles signs and radix automatically. The C code's strict first-character check (`if (*text != '+' && *text != '-' ...`) effectively rejects empty strings or strings starting with other punctuation. `parse::<i32>()` also rejects these, making it safe.
*   **Absolutization**: Use `i32::abs()` on the value before multiplication in Mode 1. Since the value is already guarded to `-99..=99`, `i32::abs()` will not overflow (the minimum `i32` is `-2^31`).

**Memory and Ownership:**
*   No heap allocations required for the core logic.
*   Command-line arguments are passed as `&str` slices from `env::args()`.
*   Outputs are printed using `std::fmt::Write` or `println!` directly.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0**:
    *   Input: `10 0`
    *   Output: `10\n`
    *   Branch: Helper returns `Some(10)`.

2.  **Valid Mode 1 (Positive)**:
    *   Input: `5 1`
    *   Calculation: `16777217 + 2*5 = 16777227`
    *   Output: `16777227\n`

3.  **Valid Mode 1 (Negative)**:
    *   Input: `-5 1`
    *   Calculation: `16777217 + 2*5 = 16777227` (abs used)
    *   Output: `16777227\n`

4.  **Boundary Value**:
    *   Input: `99 0`
    *   Output: `99\n`

5.  **Invalid Range (Value)**:
    *   Input: `100 0`
    *   Output: `invalid\n` (Caught by CLI bounds check)

6.  **Invalid Mode**:
    *   Input: `10 2`
    *   Output: `invalid\n` (Caught by CLI bounds check)

7.  **Malformed Input**:
    *   Input: `abc 0`
    *   Output: `invalid\n`

8.  **Extra Argument**:
    *   Input: `10 0 1`
    *   Output: `invalid\n` (argc check)

9.  **Missing Argument**:
    *   Input: `10`
    *   Output: `invalid\n` (argc check)

10. **Helper Internal Guard Verification**:
    *   If the verifier calls `conv_float_precision(100, 0)` directly, it should return `None`, resulting in CLI output `invalid conversion\n`.
