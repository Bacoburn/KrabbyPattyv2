## Rust interface

**Public Interface (Crate Root):**
```rust
pub fn conv_u8_packet(value: i32, mode: u8) -> Option<u8>
```

**Callers and Responsibilities:**
*   `main`: Parses CLI arguments (`VALUE` `MODE`), validates ranges, calls `conv_u8_packet`, and prints the result.
*   `conv_u8_packet`: The core helper. Contains the business logic for "implicit conversion" (wrapping) and mode gating. It is called directly by Kani tests across the full `i32`/`u8` domains, so it must handle all inputs gracefully per contract (returning `Option`).

**Functional Zones:**
1.  **Parsing/Validation**: `main` handles stdin/argv parsing.
2.  **Computation**: `conv_u8_packet` handles the arithmetic and wrapping logic.
3.  **Synchronization**: None required (single-threaded).
4.  **Output**: `main` handles stdout formatting and exit codes.

## Observable behavior

**Input Consumption:**
*   **Arguments**: Expects exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   **Format**: Base-10 integers with optional leading `+` or `-`. No internal whitespace allowed.
*   **Range Constraints**:
    *   `VALUE`: Must be within `-99..=99`.
    *   `MODE`: Must be `0` or `1`.

**Output Rules:**
*   **Success (Helper returns `Some(u8)`)**: Print the integer representation of the `u8` value followed by a newline (`\n`). Exit status 0.
*   **Invalid Arguments**: If argument count != 3, or parsing fails (syntax error), or values are out of specified ranges (`-99..=99`, `0..=1`): Print `invalid\n`. Exit status 0.
*   **Invalid Conversion (Helper returns `None`)**: This occurs if `mode == 1`. Print `invalid conversion\n`. Exit status 0.

**Exit Status & Stderr:**
*   All success and failure paths return exit code 0.
*   `stderr` must remain empty.

## Step-by-step implementation

1.  **Implement `conv_u8_packet`**:
    *   **Inputs**: `value: i32`, `mode: u8`.
    *   **Guard Clause**: Check if `value` is outside `-99..=99`. If so, return `None`.
    *   **Mode Check**: Check if `mode` is not `0` or `1`. If so, return `None`.
    *   **Computation (Mode 0)**:
        *   Compute absolute value: `let abs_val = value.abs()` (Note: since we guaranteed `value >= -99`, this will not overflow `i32`).
        *   Cast to `u8`: The contract states "converting a value at least 256 to uint8_t drops its high bits". However, given the guard `value <= 99`, `abs_val` is `< 100`. It always fits in `u8`.
        *   Wait, looking at the C code: `uint8_t encoded = field;`. The C code does implicit truncation.
        *   Looking at the contract: "Apply the guard before computing the result." and "Mode 0 returns `Some(value.abs() as u8)`".
        *   Implementation: `Some(abs_val as u8)`.
    *   **Computation (Mode 1)**: Return `None`.

2.  **Implement `main`**:
    *   **Check Arg Count**: If `std::env::args().count() != 3`, print `"invalid\n"` and exit(0).
    *   **Parse First Argument (`VALUE`)**:
        *   Get `argv[1]`.
        *   Use `str::parse::<i32>()`.
        *   If parsing fails (syntax error), print `"invalid\n"` and exit(0).
        *   If parsed value is not in `-99..=99`, print `"invalid\n"` and exit(0).
    *   **Parse Second Argument (`MODE`)**:
        *   Get `argv[2]`.
        *   Use `str::parse::<u8>()`.
        *   If parsing fails (syntax error), print `"invalid\n"` and exit(0).
        *   Note: `u8::from_str_radix` or standard parse will reject values > 255. The C code limits mode to `0..=1`. Standard `parse::<u8>()` allows `0..=255`. We must add a check: if parsed mode is not `0` and not `1`, print `"invalid\n"` and exit(0).
    *   **Call Helper**:
        *   Let `result = conv_u8_packet(parsed_value, parsed_mode)`.
    *   **Handle Result**:
        *   If `result.is_none()`: Print `"invalid conversion\n"`.
        *   If `result.is_some()`: Let `val = result.unwrap()`. Print `"{val}\n"`.
    *   **Exit**: Return 0.

**C to Rust Mapping:**
*   `parse_arg`: Replaced by `str::parse::<T>()` with explicit range checks in `main`. The C `strtol` logic for trailing chars is handled automatically by `ParseIntError` types or the `end` pointer check, but standard `parse` fails if there's trailing whitespace/non-digit content unless trimmed. The contract says "no whitespace". We assume strict input or use `trim()`? The C code requires exact match `*end == '\0'`. `str::parse` does not allow trailing characters. So standard `parse` is sufficient for syntax validation.
*   `compute`: Replaced by `conv_u8_packet`.

## Rust ownership and safety decisions

*   **Pointer/Allocation**: No pointers or manual allocations used in Rust. Input strings are borrowed from `&[String]` via `std::env::args()`.
*   **Safety Types**:
    *   `i32` for value storage.
    *   `u8` for mode and result.
    *   `Option<u8>` to represent the successful conversion or failure (`None`).
*   **Bounds and Conversions**:
    *   The contract mandates rejecting values outside `-99..=99`. This prevents any potential ambiguity with negative numbers in unsigned contexts, though Rust's `abs()` on `i32` is safe for this range.
    *   `value.abs() as u8`: Since `abs_val < 100`, this cast always succeeds (does not panic). The contract mentions "implicit conversion... drops high bits" from the C perspective, but since our guard ensures the value fits in a byte (`< 256`), the Rust cast is well-defined and safe.
    *   `mode: u8`: The parser must ensure mode is strictly 0 or 1. `str::parse::<u8>()` will succeed for modes `2..=255`. We must explicitly check `if mode != 0 && mode != 1`.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0, Positive Value**:
    *   Input: `10 0`
    *   Path: `conv_u8_packet(10, 0)` -> `Some(10)`
    *   Output: `10\n`
2.  **Valid Mode 0, Negative Value**:
    *   Input: `-10 0`
    *   Path: `conv_u8_packet(-10, 0)` -> `abs(-10)=10` -> `Some(10)`
    *   Output: `10\n`
3.  **Valid Mode 0, Boundary Value**:
    *   Input: `-99 0`
    *   Path: `conv_u8_packet(-99, 0)` -> `abs(-99)=99` -> `Some(99)`
    *   Output: `99\n`
4.  **Valid Mode 0, Zero**:
    *   Input: `0 0`
    *   Path: `conv_u8_packet(0, 0)` -> `abs(0)=0` -> `Some(0)`
    *   Output: `0\n`
5.  **Mode 1 (Invalid Conversion)**:
    *   Input: `50 1`
    *   Path: `conv_u8_packet(50, 1)` -> `mode == 1` check fails logic? No, contract says "Mode 1 returns None".
    *   Output: `invalid conversion\n`
6.  **Out of Range Value (Positive)**:
    *   Input: `100 0`
    *   Path: Parser check `value < -99 || value > 99` -> true.
    *   Output: `invalid\n`
7.  **Out of Range Value (Negative)**:
    *   Input: `-100 0`
    *   Path: Parser check `value < -99 || value > 99` -> true.
    *   Output: `invalid\n`
8.  **Invalid Mode (Outside 0/1 but valid u8)**:
    *   Input: `50 2`
    *   Path: Parser parses `2` successfully into `u8`. Explicit check `mode != 0 && mode != 1` -> true.
    *   Output: `invalid\n`
9.  **Syntax Error**:
    *   Input: `abc 0`
    *   Path: `parse::<i32>()` fails.
    *   Output: `invalid\n`
10. **Trailing Characters**:
    *   Input: `50a 0`
    *   Path: `parse::<i32>()` fails (expects full string parse).
    *   Output: `invalid\n`
11. **Missing Arguments**:
    *   Input: `50`
    *   Path: Arg count check fails.
    *   Output: `invalid\n`

**Verification Properties:**
*   The helper `conv_u8_packet` must return `None` for any `mode != 0/1`.
*   The helper must return `None` for any `value < -99` or `value > 99`.
*   For valid inputs (`-99..=99`, mode `0`), the result must be `Some(value.abs() as u8)`.
*   Standard library parsing is used for robustness; no external crates.
