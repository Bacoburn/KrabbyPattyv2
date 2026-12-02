## Rust interface

The crate root must export exactly one public function:

```rust
pub fn conv_fractional_to_int(value: i32, mode: u8) -> Option<i32>
```

**Call Structure:**
*   `main` (or equivalent entry point) calls `conv_fractional_to_int`.
*   **Parsing**: Handled entirely in `main` using standard library parsing (`i32::from_str`, etc.).
*   **Computation/Validation**: Handled entirely inside `conv_fractional_to_int`.
*   **Synchronization**: None required (single-threaded, pure function).
*   **Output**: Handled in `main` via `println!`.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   If `argc != 3`, prints `"invalid\n"` to stdout and exits with status `0`.
*   Each argument is a base-10 integer string. It may have an optional leading `+` or `-`. No whitespace is allowed within the number or between sign/digits.
*   Trailing characters (other than null terminator) make the argument invalid.
*   Values are parsed as signed integers (`i32`).

**Validation Limits:**
1.  **Value**: Must be in range `[-99, 99]`.
2.  **Mode**: Must be exactly `0` or `1`.

**Helper Logic (`conv_fractional_to_int`):**
*   **Precondition Check**: If `value < -99` or `value > 99` OR `mode != 0` and `mode != 1`, return `None`.
    *   *Note*: The contract explicitly states: "Return `None` for any value outside `-99..=99` or mode other than 0 or 1. Apply the guard before computing the result."
*   **Mode 0**: Returns `Some(value)`.
*   **Mode 1**: Always returns `None` (as per contract: "Mode 1 adds one half, so return `None` before converting any fractional part" and "Mode 1 returns `None`").

**Output Behavior:**
*   If parsing fails or range/mode checks fail in `main`: Print `"invalid\n"` to stdout. Exit code `0`. Stderr empty.
*   If helper returns `Some(result)`: Print `<result>\n` to stdout. Exit code `0`. Stderr empty.
*   If helper returns `None`: Print `"invalid conversion\n"` to stdout. Exit code `0`. Stderr empty.

## Step-by-step implementation

1.  **Define Helper Signature**:
    Implement `pub fn conv_fractional_to_int(value: i32, mode: u8) -> Option<i32>` at the crate root.

2.  **Implement Guard Checks (Order Matters)**:
    Inside the helper:
    *   Check if `value` is out of bounds `[-99, 99]`. If so, return `None`.
    *   Check if `mode` is not `0` and not `1`. If so, return `None`.
    
3.  **Compute Result**:
    *   If `mode == 0`: Return `Some(value)`.
    *   If `mode == 1`: Return `None`.

4.  **Implement Main Entry Point**:
    *   Check `std::env::args().count() != 3` (or similar). If true, print `"invalid\n"` and exit with code `0`.
    *   Parse `argv[1]` into `value`:
        *   Use `i32::from_str` on the string slice.
        *   On parse error: print `"invalid\n"` and exit code `0`.
    *   Parse `argv[2]` into `mode_u8`:
        *   Use `u8::from_str` or `i32::from_str` then cast/check range `0..=1`.
        *   On parse error OR value not in `0..=1`: print `"invalid\n"` and exit code `0`.
    *   Call `conv_fractional_to_int(value, mode_u8)`.

5.  **Handle Helper Result**:
    *   If `Some(res)`: Print `{res}\n` to stdout. Exit code `0`.
    *   If `None`: Print `"invalid conversion\n"` to stdout. Exit code `0`.

## Rust ownership and safety decisions

*   **Input Types**: Use `i32` for value, `u8` for mode. This aligns with the contract signature and avoids unnecessary casting overhead in the helper.
*   **Parsing Safety**: Use `i32::from_str` and `u8::from_str`. These are fallible conversions that handle overflow and invalid syntax safely without panicking (by default) or invoking undefined behavior.
*   **Bounds Checking**: The explicit check `value >= -99 && value <= 99` and `mode == 0 || mode == 1` prevents any potential issues with large inputs passed directly to the helper by external crates/verifiers.
*   **Arithmetic**: In Mode 0, no arithmetic is performed on `value`. In Mode 1, no computation occurs (immediate `None`). Therefore, no signed integer overflow or truncation risks exist in the Rust implementation itself.
*   **Output**: Use `println!` for stdout. This ensures a newline is always appended as required.
*   **Exit Codes**: Use `std::process::exit(0)` explicitly to ensure status 0 even on "invalid" inputs, matching C's `return 0`.

## Boundary cases and verification

| Input (Value Mode) | Expected Output | Reason / Branch |
| :--- | :--- | :--- |
| `0 0` | `Some(0)` -> `0\n` | Mode 0, valid range. |
| `-99 0` | `Some(-99)` -> `-99\n` | Lower bound of value. |
| `99 0` | `Some(99)` -> `99\n` | Upper bound of value. |
| `-100 0` | `invalid conversion\n` | Value out of bounds check in helper. |
| `100 0` | `invalid conversion\n` | Value out of bounds check in helper. |
| `50 1` | `invalid conversion\n` | Mode 1 always returns None. |
| `50 2` | `invalid\n` (in main) | Mode out of bounds in main parsing. |
| `50 -1` | `invalid\n` (in main) | Mode negative/unparseable in main. |
| `abc 0` | `invalid\n` (in main) | Parse failure for value. |
| `50 xyz` | `invalid\n` (in main) | Parse failure for mode. |
| `50` | `invalid\n` (in main) | Argument count check (`argc != 3`). |
| `+99 0` | `Some(99)` -> `99\n` | Positive sign parsing success. |
| `-99 0` | `Some(-99)` -> `-99\n` | Negative sign parsing success. |
| `100 0` | `invalid conversion\n` | Helper returns None due to range check. Note: Main parsing succeeds, but helper guard rejects it. |

**Verification Properties:**
*   The helper is pure and stateless.
*   The helper's behavior is independent of CLI parsing errors. It must strictly adhere to the `[-99, 99]` and `{0, 1}` constraints regardless of how it was called.
*   Output format matches exactly: integer + newline, or specific error strings + newline.
