## Rust interface

The crate root must expose the following function:

```rust
pub fn conv_signed_comparison(value: i32, mode: u8) -> Option<i32>
```

**Callers:**
*   `main` (in `src/main.rs`) must parse CLI arguments and call this helper.
*   Verifiers (Kani/Proptest) may call this function directly with arbitrary `i32` and `u8` inputs to check invariants across the full domain.

**Responsibilities:**
1.  **Parsing/Validation**: Handled entirely in `main`. It validates argument count, string syntax, value range (`-99..=99`), and mode validity (`0` or `1`).
2.  **Computation**: Handled inside `conv_signed_comparison`.
3.  **Output**: Handled in `main` via `println!` or `write!` to `stdout`.
4.  **Error Reporting**: Handled in `main` by printing specific strings to `stdout`.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   If `argc != 3`, prints `invalid\n` and exits with status 0.
*   Arguments are base-10 integers, optionally prefixed by `+` or `-`. No whitespace allowed inside the number.
*   **Value Parsing**: Must accept `-99` to `99`.
*   **Mode Parsing**: Must accept `0` to `1`.
*   Trailing characters after the number (e.g., `1a`) constitute invalid syntax.

**Output:**
*   **Success (Helper returns `Some(res)`)**: Prints `<res>\n` to stdout. Exit status 0.
*   **Invalid Arguments/Range**: Prints `invalid\n` to stdout. Exit status 0.
*   **Valid Args but Helper Returns `None`**: Prints `invalid conversion\n` to stdout. Exit status 0.

**Helper Logic (`conv_signed_comparison`):**
*   If `value` is not in `-99..=99` (inclusive) OR `mode` is not `0` or `1`: Returns `None`.
*   **Mode 0**:
    *   Computes `delta = abs(value)` as a signed integer.
    *   Compares `delta < 10`.
    *   If true, returns `Some(1)`. Else returns `Some(0)`.
*   **Mode 1**:
    *   Returns `Some(1)` unconditionally (as per contract: "Mode 1 illustrates the bug... Return 1").

**Stderr:**
*   Always empty.

## Step-by-step implementation

1.  **Implement `conv_signed_comparison` in `src/lib.rs`**:
    *   **Precondition Check**:
        *   If `value < -99 || value > 99`, return `None`.
        *   If `mode != 0 && mode != 1`, return `None`.
    *   **Mode 0 Logic**:
        *   Compute `abs_val = value.unsigned_abs() as i32` (or use `if value < 0 { -value } else { value }` to avoid `i32::MIN` edge cases, though `-99` is safe).
        *   Compare `abs_val < 10`.
        *   Return `Some(if abs_val < 10 { 1 } else { 0 })`.
    *   **Mode 1 Logic**:
        *   Return `Some(1)`.

2.  **Implement `main` in `src/main.rs`**:
    *   Check `std::env::args().count()`. If not 3, print `"invalid"` and exit 0.
    *   Extract `argv[1]` as `value_str` and `argv[2]` as `mode_str`.
    *   **Parse Value**:
        *   Use `i32::from_str_radix(value_str, 10)`? No, standard parsing handles `+/-` but we need strict bounds checking similar to C.
        *   Better: Implement a manual parser or use `str::parse::<i32>()` and check for errors, then clamp/check range `-99..=99`.
        *   Constraint Check: After parsing, ensure the result is `>= -99` and `<= 99`.
    *   **Parse Mode**:
        *   Use `u8::from_str_radix(mode_str, 10)` or manual char check.
        *   Constraint Check: Ensure result is `0` or `1`.
    *   **Dispatch**:
        *   If parsing fails OR range checks fail: Print `"invalid"` to stdout. Exit 0.
        *   If both parse successfully: Call `conv_signed_comparison(value, mode)`.
        *   Match on Result:
            *   `Some(res)`: Print `{res}` to stdout.
            *   `None`: Print `"invalid conversion"` to stdout.
        *   Exit 0.

## Rust ownership and safety decisions

*   **No Heap Allocations**: Use stack-only primitives. `String` is only needed temporarily for CLI args if not passed by reference, but `std::env::args()` returns an iterator yielding owned strings. Borrow them directly.
*   **Integer Safety**:
    *   `value.abs()`: Since `value` is bounded by `-99..=99`, `i32::abs()` is safe and cannot overflow.
    *   `mode`: Bounded to `0..=1`. No arithmetic on mode other than comparison.
*   **Type Conversions**:
    *   `u8` from parsing: Safe if validated against `0..=1`.
    *   Comparison `delta < 10`: Both are `i32`. No implicit unsigned conversion occurs in Rust like C does here, which is the point of the contract's "repaired" behavior. The contract explicitly asks to compare in a signed type that can represent both inputs (conceptually mapping the C unsigned limit logic to a safe signed comparison).
*   **Error Representation**: `Option<i32>` perfectly maps to the valid/invalid state machine required by the helper.

## Boundary cases and verification

**Helper Invariants:**
*   `value = -99`: Mode 0 -> `abs(-99) = 99`. `99 < 10` is false. Returns `Some(0)`.
*   `value = 99`: Mode 0 -> `abs(99) = 99`. `99 < 10` is false. Returns `Some(0)`.
*   `value = -10`: Mode 0 -> `abs(-10) = 10`. `10 < 10` is false. Returns `Some(0)`.
*   `value = -9`: Mode 0 -> `abs(-9) = 9`. `9 < 10` is true. Returns `Some(1)`.
*   `value = 0`: Mode 0 -> `abs(0) = 0`. `0 < 10` is true. Returns `Some(1)`.
*   `mode = 2`: Returns `None`.
*   `value = -100`: Returns `None`.
*   `value = 100`: Returns `None`.

**CLI Boundary Cases:**
*   **Exact Bounds**: `-99 0`, `99 1` must succeed.
*   **Out of Bounds**: `-100 0`, `100 1`, `0 2` must print `invalid`.
*   **Malformed Syntax**:
    *   `+10 0`: Valid format, value out of range? No, `10` is valid. Wait, contract says value outside `-99..=99` is invalid for the helper. CLI validation must also enforce this. So `100 0` is invalid.
    *   `abc 0`: Invalid syntax -> `invalid`.
    *   `10 0b`: Invalid syntax -> `invalid`.
    *   `10 :0`: Invalid syntax (colon not digit/sign) -> `invalid`.
*   **Missing Args**: `./program 10` -> argc != 3 -> `invalid`.
*   **Extra Args**: `./program 10 0 1` -> argc != 3 -> `invalid`.

**Verification Properties:**
*   Ensure `conv_signed_comparison(-99, 0) == Some(0)`.
*   Ensure `conv_signed_comparison(-9, 0) == Some(1)`.
*   Ensure `conv_signed_comparison(50, 1) == Some(1)`.
*   Ensure `conv_signed_comparison(-100, 0) == None`.
*   Ensure `conv_signed_comparison(50, 2) == None`.
