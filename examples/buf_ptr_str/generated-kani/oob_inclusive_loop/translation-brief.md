## Rust interface

The crate must expose exactly one public function:

```rust
pub fn oob_inclusive_loop(value: i32, mode: u8) -> Option<i32>
```

**Call Site**: `main` (or the entry point) parses CLI arguments and calls this function.

**Responsibilities within `oob_inclusive_loop`**:
1.  **Validation**: Reject inputs outside `-99..=99` for `value` and `{0, 1}` for `mode` by returning `None`.
2.  **Computation (Mode 0)**: If `mode == 0`, compute the sum of `readings = [value, 3, 5, 7]` using indices `0..4` (inclusive bound logic equivalent to `index < count`).
3.  **Repair (Mode 1)**: If `mode == 1`, the C code exhibits undefined behavior due to an out-of-bounds read (`readings[count]`). The contract mandates returning `None`.

**Responsibilities within `main`**:
1.  **Input Parsing**: Read two base-10 integers from `argv[1]` and `argv[2]`. Enforce ranges `-99..=99` for the first and `0..1` for the second.
2.  **Output**: Print the inner value (if `Some`) or "invalid" (if `None` or parse error) followed by a newline.
3.  **Exit Status**: Always exit with code 0. Never write to stderr.

## Observable behavior

**Input**:
-   Exactly two command-line arguments (`argv[1]`, `argv[2]`).
-   Format: Optional leading `+` or `-`, followed by one or more digits `[0-9]`. No whitespace allowed inside the number string.
-   `argv[1]` must parse to an integer in `[-99, 99]`.
-   `argv[2]` must parse to an integer in `[0, 1]`.
-   Trailing characters after the last digit cause rejection.

**Output (stdout)**:
-   **Success**: `<computed_integer>\n` where the integer is `value + 15`.
    -   Note: `readings[0]+readings[1]+readings[2]+readings[3] = value + 3 + 5 + 7 = value + 15`.
-   **Invalid Input/Mode**: `invalid\n`
    -   Triggered if: `argc != 3`, parsing fails, `value` out of bounds, or `mode` is not 0 or 1.
    -   Triggered if `oob_inclusive_loop` returns `None` (including Mode 1).

**Output (stderr)**:
-   Empty for all paths.

**Exit Status**:
-   `0` for all paths, including errors and invalid modes.

## Step-by-step implementation

1.  **Implement `oob_inclusive_loop(value: i32, mode: u8) -> Option<i32>`**:
    *   **Pre-condition Check**:
        *   If `value < -99` or `value > 99`, return `None`.
        *   If `mode != 0` and `mode != 1`, return `None`.
    *   **Mode Logic**:
        *   If `mode == 1`: Return `None` immediately (repaired UoB).
        *   If `mode == 0`:
            *   Define the array: `let readings = [value, 3, 5, 7];`
            *   Compute sum using checked arithmetic or standard addition (since max possible sum is $99+15=114$ and min is $-99+15=-84$, which fits in `i32` safely without overflow/underflow concerns for this specific logic).
            *   Result: `Some(value + 15)`.

2.  **Implement Helper for CLI Parsing (`parse_cli_arg`)**:
    *   Input: `&str`.
    *   Output: `Option<i32>`.
    *   Logic:
        *   Check if string is empty. If so, return `None`.
        *   Use `i64::from_str_radix(s, 10)` to parse into a wider type to detect overflow before clamping.
        *   Verify the entire string was consumed (if using `from_str`, it already handles this; if using `strtol` logic manually, ensure no trailing non-whitespace). Standard Rust `str::parse::<i64>` is sufficient as it rejects trailing garbage.
        *   Check range: `min..=max`.
        *   Cast to `i32` and return `Some`.

3.  **Implement `main()`**:
    *   Access `std::env::args()`.
    *   Verify `args.len() == 3`. If not, print "invalid\n" and exit 0.
    *   Extract `value_str = args[1]` and `mode_str = args[2]`.
    *   Parse `value`: `parse_cli_arg(&value_str, -99, 99)`. If `None`, print "invalid\n" and exit 0.
    *   Parse `mode`: `parse_cli_arg(&mode_str, 0, 1)`. If `None`, print "invalid\n" and exit 0.
    *   Call `result = oob_inclusive_loop(value, mode as u8)`.
    *   If `result.is_none()`, print "invalid\n".
    *   Else, print `"{result.unwrap()}\n"`.
    *   Exit with status 0.

## Rust ownership and safety decisions

**Pointer/Array Handling**:
*   The C code uses a stack array `int readings[]` on the stack frame of `compute`. In Rust, this maps to a local array `[i32; 4]` or a slice `[&[i32]]`.
*   **No Raw Pointers**: Avoid raw pointers. Use standard arrays and indexing.
*   **Bounds Safety**: The contract explicitly requires handling the OOB case for Mode 1 by returning `None`, not by simulating C's UoB behavior via unsafe code or panics (unless panic is acceptable for verification, but the contract says "repaired result"). Therefore, we do *not* need to implement index 4 access. We simply short-circuit before any array access in Mode 1.

**Integer Conversions**:
*   `strtol` returns `long`. In Rust, parsing directly to `i64` prevents overflow issues during conversion from string that might occur with `i32::from_str` on very large inputs (though `i32::from_str` handles overflow by returning `Err`). Using `i64` as an intermediate step for range checking is safer and clearer.
*   Casting `u8` mode to `i32` or keeping as `u8` is fine, but ensure strict equality checks `mode == 0` / `mode == 1`.

**State Management**:
*   No global state or persistent buffers. All state is local to the function call or `main`.
*   `None` represents both "logical invalid mode" and "input parsing failure". The contract treats them identically at the output stage (print "invalid").

## Boundary cases and verification

**Representative Inputs**:
1.  **Valid Mode 0, Normal Value**:
    *   Input: `"50 0"`
    *   `oob_inclusive_loop(50, 0)` -> `Some(65)`
    *   Output: `65\n`
2.  **Valid Mode 0, Negative Value**:
    *   Input: `"-10 0"`
    *   `oob_inclusive_loop(-10, 0)` -> `Some(5)`
    *   Output: `5\n`
3.  **Boundary Value (-99)**:
    *   Input: `"-99 0"`
    *   `oob_inclusive_loop(-99, 0)` -> `Some(-84)`
    *   Output: `-84\n`
4.  **Boundary Value (99)**:
    *   Input: `"99 0"`
    *   `oob_inclusive_loop(99, 0)` -> `Some(114)`
    *   Output: `114\n`
5.  **Invalid Mode (Mode 1 - Repaired)**:
    *   Input: `"50 1"`
    *   `oob_inclusive_loop(50, 1)` -> `None`
    *   Output: `invalid\n`
6.  **Invalid Mode (Other)**:
    *   Input: `"50 2"`
    *   `oob_inclusive_loop(50, 2)` -> `None`
    *   Output: `invalid\n`
7.  **Value Out of Range (Low)**:
    *   Input: `"-100 0"`
    *   Parsing fails range check.
    *   Output: `invalid\n`
8.  **Value Out of Range (High)**:
    *   Input: `"100 0"`
    *   Parsing fails range check.
    *   Output: `invalid\n`
9.  **Parsing Error**:
    *   Input: `"abc 0"`
    *   Parse fails.
    *   Output: `invalid\n`
10. **Trailing Garbage**:
    *   Input: `"50 0x"`
    *   Parse fails (non-digit char).
    *   Output: `invalid\n`
11. **Wrong Arg Count**:
    *   Input: `"50"`
    *   Length check fails.
    *   Output: `invalid\n`

**Invariants to Check**:
*   Mode 1 always results in `None`.
*   Value outside `-99..=99` always results in `None` (parsing or validation).
*   Mode not 0/1 always results in `None` (validation).
*   Exit status is always 0.
*   No output to stderr.
