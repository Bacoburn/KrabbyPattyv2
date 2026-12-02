## Rust interface

The crate root must expose exactly one public function with the following signature:

```rust
pub fn div_zero_elapsed(value: i32, mode: u8) -> Option<i32>
```

**Callers and Responsibilities:**
*   **`main` (or equivalent entry point):** Responsible for CLI argument parsing (`VALUE MODE`), validation of bounds/mode, and dispatching to `div_zero_elapsed`. It handles all I/O (reading from `std::env::args`, writing to `stdout`/`stderr`).
*   **`div_zero_elapsed`:** A pure helper. Responsible strictly for:
    *   Guarding `value` against `-99..=99`.
    *   Guarding `mode` against `0` and `1`.
    *   Computing the result based on mode logic using safe arithmetic.

## Observable behavior

**Input Consumption:**
*   The program expects exactly two command-line arguments: `argv[1]` (VALUE) and `argv[2]` (MODE).
*   **Argument Syntax:** Each argument is a base-10 integer. It may have an optional leading `+` or `-`. No whitespace is allowed between the sign and digits, nor between value and mode in the string itself (handled by standard argv splitting). The entire string must be consumed (`end == text` check in C corresponds to checking that no trailing non-null characters exist after parsing).
*   **Limits:**
    *   `VALUE`: `-99` to `99` inclusive.
    *   `MODE`: Must be `0` or `1`.

**Output and Exit Status:**
*   **Success (Valid Input + Valid Computation):** Prints the computed integer followed by `\n` to `stdout`. Exit status `0`.
*   **Rejection (Invalid Input):** If argument count != 3, or parsing fails (non-numeric, out of bounds, invalid mode), prints `invalid\n` to `stdout`. Exit status `0`.
*   **Logic Failure (Valid Input + Undefined/Forbidden Computation):** If inputs are valid but the helper returns `None` (specifically Mode 1 in this contract), prints `division error\n` to `stdout`. Exit status `0`.
*   **Error Handling:** No output to `stderr`. All errors result in exit code `0`.

**Repaired Behavior:**
*   C `mode == 1` path: `start = 10`, `end = 10`, `elapsed = 0`. Division `(2 * value) / 0` is Undefined Behavior.
*   Rust Repair: Return `None`. The CLI wrapper interprets this as printing `division error`.

## Step-by-step implementation

1.  **CLI Argument Extraction:**
    *   Access `std::env::args()`.
    *   Convert to iterator, collect or peek at first two arguments after program name (`argv[0]`).
    *   Check if `args.len() < 4` (program + 2 args). If so, print `invalid\n` and return.

2.  **Argument Parsing & Validation:**
    *   Implement a helper function or inline logic to parse `VALUE`:
        *   Check for optional `+` or `-` at index 0.
        *   Parse remaining digits using `i32::from_str_radix` or manual accumulation.
        *   Verify no trailing characters exist in the string slice.
        *   Check if parsed `value` is within `-99..=99`. If not, print `invalid\n` and return.
    *   Implement parsing for `MODE`:
        *   Must be exactly `"0"` or `"1"`.
        *   Check length == 1 and character is valid digit.
        *   Convert to `u8`. If not 0 or 1, print `invalid\n` and return.

3.  **Helper Invocation (`div_zero_elapsed`):**
    *   Call `div_zero_elapsed(value, mode)`.

4.  **Result Handling in `main`:**
    *   Match on `Option<i32>`:
        *   `Some(result)`: Print `{result}\n` to stdout.
        *   `None`: Print `division error\n` to stdout.
    *   Return exit code 0.

5.  **Helper Implementation Details (`div_zero_elapsed`):**
    *   **Guard:** Check if `value < -99 || value > 99`. If true, return `None`.
    *   **Guard:** Check if `mode != 0 && mode != 1`. If true, return `None`.
    *   **Mode 0 Logic:**
        *   Define `start: i32 = 10`.
        *   Define `end: i32 = 14` (since `mode == 0`).
        *   Calculate `elapsed: i32 = end - start` (which is `4`).
        *   Calculate numerator: `(2_i32 * value)`. Use checked multiplication if desired, though overflow for `value` in `-99..=99` with factor 2 cannot overflow `i32`.
        *   Calculate rate: `numerator.checked_div(elapsed)`. Since `elapsed` is 4 (non-zero), this will succeed and return `Some(...)`.
        *   Return the result of `checked_div`.
    *   **Mode 1 Logic:**
        *   Define `start: i32 = 10`.
        *   Define `end: i32 = start` (10).
        *   Calculate `elapsed: i32 = end - start` (which is `0`).
        *   Return `None` immediately to avoid division by zero, adhering to the contract's repaired behavior for this UB path.

## Rust ownership and safety decisions

*   **Ownership:** No heap allocations are required. Strings can be borrowed from `std::env::args()`. Primitive types (`i32`, `u8`) are copied by value.
*   **Parsing:** Use `&str` slicing for input validation. Avoid `to_string()` conversions unless necessary for debugging. `i32::from_str_radix` or manual parsing handles the "no whitespace" and "sign" requirements.
*   **Bounds Checks:** The guard in `div_zero_elapsed` prevents invalid ranges from reaching arithmetic logic. This is critical because Kani verifies against the full domain.
*   **Signed Conversions:** Inputs are parsed directly into `i32`. Mode is `u8`. Comparison with literal `0` and `1` works safely due to type coercion or explicit casting if needed, but `mode != 0 && mode != 1` on `u8` is safe.
*   **Overflow:** `(2 * value)` where `value \in [-99, 99]` results in `[-198, 198]`, which fits safely in `i32`. No wrapping arithmetic needed for this range.

## Boundary cases and verification

| Input Case | Expected Output | Branch/Invariant Exercised |
| :--- | :--- | :--- |
| `VALUE=50 MODE=0` | `Some((100)/4)` -> `25` | Mode 0, positive value, normal path |
| `VALUE=-50 MODE=0` | `Some((-100)/4)` -> `-25` | Mode 0, negative value |
| `VALUE=99 MODE=0` | `Some(198/4)` -> `49` (integer div) | Max valid value, truncation check |
| `VALUE=-99 MODE=0` | `Some(-198/4)` -> `-49` | Min valid value, truncation check |
| `VALUE=100 MODE=0` | `invalid` | Value out of bounds guard |
| `VALUE=-100 MODE=0` | `invalid` | Value out of bounds guard |
| `VALUE=50 MODE=1` | `division error` | Mode 1 repair path (was UB) |
| `VALUE=50 MODE=2` | `invalid` | Invalid mode check in helper/main |
| `VALUE=50 MODE=abc` | `invalid` | Parsing failure |
| `VALUE=+50 MODE=0` | `Some(...)` -> `25` | Positive sign parsing |
| `VALUE=-50 MODE=0` | `Some(...)` -> `-25` | Negative sign parsing |
| `VALUE=5 MODE=1` | `division error` | Mode 1 with small value |
| Empty input (`./prog`) | `invalid` | Arg count check |
| One arg (`./prog 5`) | `invalid` | Arg count check |
| Extra args (`./prog 5 0 7`) | Ignore extra / Handle as per main logic (typically just take first 2) | The contract says "Read exactly two arguments". Standard CLI practice ignores extras or fails. Given C `argc != 3`, we must reject if `args.len() != 4` (including exe). |

**Verification Properties:**
1.  **Guard Correctness:** Verify that any `value` outside `[-99, 99]` returns `None` from the helper or `invalid` from CLI before calling helper.
2.  **Mode Safety:** Verify that `mode != 0 && mode != 1` results in `None`.
3.  **Zero Division Repair:** Verify that for `mode == 1`, the result is strictly `None` and does not panic or execute undefined division.
4.  **Arithmetic Correctness:** For `mode == 0`, verify `(2 * value) / 4` matches integer division rules (truncation towards zero).
5.  **CLI Output Consistency:** Ensure `invalid`, `division error`, and numeric results are printed to `stdout` with exactly one newline, and exit code is always 0.
