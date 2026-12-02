## Rust interface

The crate root must expose the following public API. No other modules need to be public.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    ShortWrite,
}

/// Processes `value` in `mode`.
/// 
/// - Returns `Ok(result)` on success.
/// - Returns `Err(InvalidInput)` if value is not in `-99..=99` or mode is not `0` or `1`.
/// - Returns `Err(ShortWrite)` if mode is `1` (simulating a short write error).
pub fn err_short_write(value: i32, mode: u8) -> Result<i32, Error>;
```

**Call Structure:**
*   `main` parses CLI arguments (`argv[1]`, `argv[2]`).
*   `main` calls `err_short_write`.
*   `main` prints the result based on the `Result` type returned by the helper.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments: `VALUE` and `MODE`.
*   **Argument Parsing:** Must handle optional leading `+` or `-`, followed by digits. No whitespace is allowed between characters.
*   **Validation:**
    *   `VALUE` must parse to an integer in the range `-99..=99`.
    *   `MODE` must parse to an integer in the range `0..=1`.
    *   If `argc != 3`, or parsing fails (syntax error, overflow, out of range), input is considered malformed.

**Output and Exit Status:**
*   **Success (`Ok(val))`:** Prints `<val>\n` to stdout. Exit code 0.
*   **Error `ShortWrite` (`Err(Error::ShortWrite)`):** Prints `short write\n` to stdout. Exit code 0.
*   **Error `InvalidInput` (`Err(Error::InvalidInput)`):** Prints `invalid\n` to stdout. Exit code 0.
*   **CLI Argument Count Mismatch:** If `argc != 3`, prints `invalid\n` to stdout. Exit code 0.

**Constraints:**
*   All output goes to `stdout`.
*   `stderr` must remain empty.
*   Exit status is always `0`, even for invalid inputs.

## Step-by-step implementation

1.  **Define Types and Helper Function**:
    *   Define `pub enum Error { InvalidInput, ShortWrite }`.
    *   Implement `pub fn err_short_write(value: i32, mode: u8) -> Result<i32, Error>`.

2.  **Implement Validation in Helper**:
    *   **Mode Check**: If `mode != 0` and `mode != 1`, return `Err(Error::InvalidInput)`.
    *   **Value Range Check**: If `value < -99` or `value > 99`, return `Err(Error::InvalidInput)`.

3.  **Implement Computation Logic in Helper**:
    *   Calculate `requested`: Use `value.abs()` as `u32` (safe because value is within `-99..=99`), then add `1`. Cast to `i32` for the return type. Note: `abs` on `i32::MIN` is unsafe, but since we bounded value to `-99..=99`, this is safe.
    *   **Branch on Mode**:
        *   **Mode 0**: Return `Ok(requested)`. The C code computes `capacity = requested`, calls `write_chunk` (which returns `requested`), and returns `requested`.
        *   **Mode 1**: Return `Err(Error::ShortWrite)`. The contract explicitly states mode 1 returns this error. The C code calculates `capacity = requested - 1` and calls `write_chunk`, which would return `requested - 1`, but the contract mandates returning the error for this path.

4.  **Implement CLI Parsing in `main`**:
    *   Check if `std::env::args().len() != 3`. If so, print `"invalid"` and exit with code 0.
    *   Extract `argv[1]` (value_str) and `argv[2]` (mode_str).

5.  **Parse Arguments**:
    *   Create a helper or use logic to parse a string into an `i32` with strict bounds checking.
    *   **Syntax Check**: Ensure the string matches `[+-]?[0-9]+` and has no trailing characters. Use `str.parse::<i32>()` but verify it doesn't overflow or contain non-digit/non-sign chars if standard parsing isn't strict enough (standard `parse` handles leading whitespace by default in some contexts? No, `str::parse` does *not* ignore whitespace unless specified, but it *does* reject trailing characters. However, we must ensure no internal whitespace. The C code checks `*end != '\0'`).
    *   **Bounds Check**: After parsing to `i32`, verify `-99 <= value <= 99` and `0 <= mode <= 1`.

6.  **Handle Parse Failures**:
    *   If `parse_arg` fails for either argument (syntax error or out of bounds), print `"invalid"` to stdout and exit with code 0.

7.  **Call Helper and Print Result**:
    *   Call `err_short_write(value, mode)`.
    *   Match on the `Result`:
        *   `Ok(res)` -> print `{res}\n`.
        *   `Err(Error::ShortWrite)` -> print `"short write\n"`.
        *   `Err(Error::InvalidInput)` -> print `"invalid\n"` (though validation happens before call, this handles verifier edge cases).

8.  **Exit**: Return code 0.

## Rust ownership and safety decisions

*   **No Heap Allocation**: The C code uses stack-based variables and no dynamic allocation. Rust implementation should use `String` for parsed segments if necessary, but ideally use `&str` from CLI args directly to avoid allocation where possible. However, `parse::<i32>()` on `&str` returns a `Result<i32, ParseIntError>`, which is efficient.
*   **Integer Safety**:
    *   `value.abs()`: Since we validate `value` in `-99..=99` before calling `abs`, there is no overflow risk (`i32::MIN` is excluded).
    *   `requested = abs(value) + 1`: Max value is `99 + 1 = 100`. Fits easily in `u32` and `i32`.
*   **Error Representation**: Use the specific `Error` enum to distinguish between invalid input and the simulated short write. This allows the verifier to check exact outcomes.
*   **Input Bounds**: The contract requires checking `-99..=99` and `0..=1` explicitly in the helper, regardless of CLI limits. The CLI should also validate these ranges before calling the helper to provide user-friendly "invalid" messages, but the helper must enforce them as a precondition for logical correctness in verification contexts.

## Boundary cases and verification

*   **Value = -99**: `abs(-99) + 1 = 100`. Mode 0 -> `Ok(100)`.
*   **Value = 99**: `abs(99) + 1 = 100`. Mode 0 -> `Ok(100)`.
*   **Value = -100**: Out of bounds. CLI prints `invalid`. Helper called directly with `-100` returns `Err(InvalidInput)`.
*   **Value = 0**: `abs(0) + 1 = 1`. Mode 0 -> `Ok(1)`.
*   **Mode = 0**: Defined path. Returns calculated positive integer.
*   **Mode = 1**: Bug simulation path. Returns `Err(ShortWrite)`.
*   **Mode = 2**: Invalid mode. Helper returns `Err(InvalidInput)`. CLI prints `invalid`.
*   **Value with leading `+`**: `"+50"` should parse to `50`.
*   **Value with leading `-`**: `"-50"` should parse to `-50`.
*   **Trailing whitespace in argument**: ` "50 "` (if passed as part of argv) -> C code checks `*end != '\0'`, so this would be invalid. Rust `str::parse` also rejects trailing characters for integer parsing if the whole string isn't consumed? Actually, `str::parse` requires the entire string to be parsed. So `"50 "` fails parse.
*   **Empty argument**: Fails parse. Prints `invalid`.
*   **Non-numeric argument**: `"abc"` -> Fails parse. Prints `invalid`.
*   **Overflow in parsing**: `"100"` is valid parse but out of bounds for value. CLI catches it and prints `invalid`. If the verifier calls the helper with `100`, it gets `Err(InvalidInput)`.
