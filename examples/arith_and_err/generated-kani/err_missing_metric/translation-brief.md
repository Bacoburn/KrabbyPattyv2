## Rust interface

The crate root must expose the following public API:

```rust
/// Errors returned by `err_missing_metric`.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// The input value or mode was outside the supported range.
    InvalidInput,
    /// The input mode indicates a missing metric (mode 1).
    MissingMetric,
}

/// Compute a score based on `value` and `mode`.
///
/// # Arguments
/// * `value` - An integer in `-99..=99`.
/// * `mode` - Must be `0` or `1`.
///
/// # Returns
/// * `Ok(result)` if mode is 0. The result is `2 * |value| + 10`.
/// * `Err(MissingMetric)` if mode is 1.
/// * `Err(InvalidInput)` if value is outside `-99..=99` or mode is not 0/1.
pub fn err_missing_metric(value: i32, mode: u8) -> Result<i32, Error>
```

**Callers:**
*   **`main`**: Parses CLI arguments and calls `err_missing_metric`. Maps the `Result` to stdout strings and exit status 0.
*   **Proof Harness (Kani)**: Calls `err_missing_metric` directly across full `i32`/`u8` domains.

**Responsibility Split:**
*   **Parsing/Validation**: `main` validates argument count, syntax, range (`-99..=99` for value, `0..=1` for mode).
*   **Computation/Logic**: `err_missing_metric` handles the core logic, including the "missing metric" sentinel handling and arithmetic.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments (`argv[1]` and `argv[2]`).
*   Each argument is parsed as a base-10 signed integer with an optional leading `+` or `-`.
*   No whitespace is allowed within the number strings (strict parsing).
*   Trailing characters in the string (other than `\0`) cause rejection.

**Validation Limits:**
*   **Value**: Must be in `-99..=99` inclusive.
*   **Mode**: Must be `0` or `1` inclusive.

**Output Formats:**
*   **Success (Mode 0)**: Prints `<computed_integer>\n` to stdout. Exit status 0.
*   **Missing Metric (Mode 1)**: Prints `missing metric\n` to stdout. Exit status 0.
*   **Invalid Input**: Prints `invalid\n` to stdout. Exit status 0.

**Error Handling Details:**
*   All outputs go to `stdout`. `stderr` remains empty.
*   The program always exits with status `0`, even on validation failure or logical error conditions defined by the contract (e.g., mode 1).
*   "Missing metric" is not a fatal error but a specific result state.

## Step-by-step implementation

1.  **Define Public API**: Implement `err_missing_metric` in `src/lib.rs`.
    *   Input: `value: i32`, `mode: u8`.
    *   Validation First: Check if `mode` is `0` or `1`. If not, return `Err(Error::InvalidInput)`.
    *   Value Range Check: Check if `value` is in `-99..=99`. If not, return `Err(Error::InvalidInput)`.
    *   Mode Logic:
        *   If `mode == 1`: Return `Err(Error::MissingMetric)`.
        *   If `mode == 0`: Proceed to computation.
    *   Computation (Mode 0):
        *   Calculate absolute value of `value` using `i32::abs(value)`. Note: `abs` on `i32::MIN` panics in debug or returns `i32::MAX` in release if not careful, but the input range `-99..=99` is safe.
        *   Compute result: `(reading as i64) * 2 + 10`. Cast back to `i32` for return. Since max input is 99, max result is `2*99+10 = 208`, fitting easily in `i32`.
        *   Return `Ok(result)`.

2.  **Implement CLI Entry Point (`main.rs`)**:
    *   Check `std::env::args()` length. If `!= 3`, print `invalid\n` and exit(0).
    *   Get arguments at index 1 and 2 as strings.
    *   Parse Argument 1 (Value):
        *   Validate syntax: Optional `+`/`-` followed by digits, no trailing chars.
        *   Convert to `i32`. Check if in `-99..=99`.
        *   If invalid syntax or out of range, print `invalid\n` and exit(0).
    *   Parse Argument 2 (Mode):
        *   Validate syntax: Optional `+`/`-` followed by digits, no trailing chars.
        *   Convert to `u8`. Check if in `0..=1`.
        *   If invalid syntax or out of range, print `invalid\n` and exit(0).
    *   Call `err_missing_metric(value, mode)`.
    *   Map Result:
        *   `Ok(v)` -> Print `{v}\n`.
        *   `Err(Error::MissingMetric)` -> Print `missing metric\n`.
        *   `Err(Error::InvalidInput)` -> Print `invalid\n`.
    *   Exit with status 0.

3.  **Parsing Helper (Optional but Recommended)**:
    *   Create a helper `parse_strict_i32(s: &str) -> Option<i32>` or similar within `main.rs` or a private module to handle the `strtol` equivalent logic strictly (checking for non-digit characters and length).

## Rust ownership and safety decisions

*   **Inputs**: `value` is `i32`, `mode` is `u8`. Passed by value. No pointers or references involved in the public API.
*   **Safety of `abs`**: The contract restricts input to `-99..=99`. `i32::abs` is safe for these values. No risk of overflow on `i32::MIN`.
*   **Arithmetic Safety**: `2 * abs(value) + 10` with max value 99 results in 208. `i32` is sufficient. No wrapping needed.
*   **Memory**: Zero allocations required for the helper. The CLI uses stack-based strings.
*   **Error Representation**: Use `Result<i32, Error>` enum as specified. This avoids unwinding and clearly separates logical errors (MissingMetric) from input validation errors (InvalidInput).

## Boundary cases and verification

**Representative Inputs:**

| Input (Value Mode) | Expected Output | Branch/Invariant Tested |
| :--- | :--- | :--- |
| `10 0` | `30\n` | Standard positive path (`2*10+10`). |
| `-10 0` | `30\n` | Absolute value of negative (`2*10+10`). |
| `0 0` | `10\n` | Zero value (`2*0+10`). |
| `99 0` | `208\n` | Max positive range boundary. |
| `-99 0` | `208\n` | Min negative range boundary. |
| `50 1` | `missing metric\n` | Mode 1 path (MissingMetric error). |
| `50 2` | `invalid\n` | Invalid mode (>1). |
| `50 -1` | `invalid\n` | Invalid mode (<0, parsed as unsigned? Contract says u8 input from CLI parsing. If CLI parses `-1` to `u8`, it's a parse error or out of range depending on implementation. The contract implies mode must be 0 or 1. Strict parsing should reject `-1` for `u8` if not careful, but `parse_arg` in C allowed signs. We must ensure `main` validates the *parsed* integer against `0..=1`). |
| `100 0` | `invalid\n` | Value out of range (>99). |
| `-100 0` | `invalid\n` | Value out of range (<-99). |
| `abc 0` | `invalid\n` | Malformed value string. |
| `10 abc` | `invalid\n` | Malformed mode string. |
| `10` | `invalid\n` | Wrong argument count. |

**Verification Properties:**
*   The helper must return `Err(InvalidInput)` for *any* `value` outside `-99..=99`, including boundaries -100 and 100.
*   The helper must return `Err(InvalidInput)` for *any* `mode` outside `0..=1`, including 255 (for u8) or negative if passed as signed (but type is u8).
*   The helper must return `Err(MissingMetric)` exactly when `mode == 1` and value is valid.
*   The CLI must strictly enforce the `-99..=99` and `0..=1` ranges before calling the helper, or rely on the helper? The contract says: "Validate the argument count, syntax, value range and supported mode in `main`." AND "Apply the guard before computing the result" inside the helper. This implies dual validation or that the helper is the source of truth for the *logic* but CLI must also be strict. Given Kani tests the helper directly, the helper *must* contain the guards. The CLI should also validate to match the "Print invalid" behavior for out-of-range inputs before calling the helper (or map Helper's InvalidInput to "invalid", which is consistent). It is safer to have the helper return `InvalidInput` for range errors and the CLI print "invalid" for that error, making them consistent.

**Consistency Check:**
*   If `main` parses a valid integer but out of range (e.g., 100), it can either check itself or call the helper. The contract says "Validate ... in main". It is best practice to validate in `main` to avoid calling the function with clearly invalid CLI inputs, but the helper *must* also guard because Kani calls it directly. Both should handle it identically.
