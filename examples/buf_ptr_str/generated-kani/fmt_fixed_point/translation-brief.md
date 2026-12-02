## Rust interface

**Public Helper:**
```rust
pub fn fmt_fixed_point(value: i32, mode: u8) -> Option<i32>
```

**Execution Flow:**
1.  **`main` (or entry point):** Parses `argv[1]` and `argv[2]`. Calls `fmt_fixed_point`. If `None`, prints `"invalid\n"` and exits with status 0.
2.  **Helper (`fmt_fixed_point`):** Performs validation of input ranges and mode validity. Returns the "repaired" integer result (hundredths representation).
3.  **Output:** Converts the helper's result to `f64`, divides by 100.0, and prints using `println!("{:.2}", ...)` followed by a newline.

**Where responsibilities belong:**
*   **Parsing/Validation:** In `main` (argument parsing) and inside `fmt_fixed_point` (business logic validation).
*   **Computation:** Inside `fmt_fixed_point` (integer arithmetic) and `main` (floating point conversion for output).
*   **Synchronization:** None required. Standalone execution.
*   **Output:** In `main`.

## Observable behavior

**Input Consumption:**
*   Reads exactly 2 command-line arguments (`argv[1]`, `argv[2]`).
*   Arguments are strings representing base-10 integers with optional leading `+` or `-`. No whitespace allowed within the number.
*   **Validation Logic (mirroring C's `parse_arg`):**
    *   First char must be digit, `+`, or `-`.
    *   Must convert to a valid integer in range `[minimum, maximum]`.
    *   `argv[1]` range: `-99..=99`.
    *   `argv[2]` range: `0..=1`.
    *   Trailing characters (other than `\0`) make the argument invalid.

**Numeric Parsing & Limits:**
*   C uses `strtol` with bounds checking `value < minimum || value > maximum`.
*   Rust must use `i32::from_str` or manual parsing, strictly enforcing `-99..=99` for value and `0..=1` for mode.

**Exit Status & Streams:**
*   **Success (Valid Input):** Exit status 0. Stdout: `<number>.00\n` (e.g., `25.00`). Stderr: Empty.
*   **Invalid Input (Arg count != 3, parse failure, out of bounds):** Exit status 0. Stdout: `invalid\n`. Stderr: Empty.
*   **Helper `None` Return:** Treated as invalid input by the contract in `main`, printing `invalid\n`.

**Repaired Behavior for Mode 1:**
*   C Code: `printf("%d\n", reading);` where `reading` is a double. This is Undefined Behavior (UB).
*   Rust Contract: Treat mode 1 as valid logic that yields `value * 25` (the exact hundredths integer representation). The helper returns this `i32`. The `main` function then converts it to `f64` and prints with `{:.2}`.
    *   Example: `value=1`, `mode=1`. C UB. Rust calculates `1 / 4.0 = 0.25`. Hundredths is `25`. Output `0.25\n`.

## Step-by-step implementation

1.  **Implement `fmt_fixed_point`**
    *   **Inputs:** `value: i32`, `mode: u8`.
    *   **Validation:**
        *   Check `mode`: If `mode != 0` and `mode != 1`, return `None`.
        *   Check `value`: If `value < -99 || value > 99`, return `None`.
    *   **Computation (Repaired):**
        *   Calculate `hundredths = value * 25`.
        *   Rationale: `value / 4.0` as hundredths is `(value * 100) / 4 = value * 25`.
        *   Return `Some(hundredths)`.
    *   **Note:** This helper must handle the full `i32`/`u8` domain safely without panicking (returning `None` for out-of-bounds).

2.  **Implement `main` logic**
    *   **Argument Count Check:**
        *   If `env::args().count() != 4` (program name + 2 args), print `"invalid\n"` and return exit code 0.
    *   **Parse Value (`argv[1]`):**
        *   Get string from `argv[1]`.
        *   Parse to `i32`. Handle `ParseIntError` by treating as invalid.
        *   Check range: `-99 <= parsed_value <= 99`. If out of range, print `"invalid\n"` and exit.
    *   **Parse Mode (`argv[2]`):**
        *   Get string from `argv[2]`.
        *   Parse to `u8` (or `i32` then cast/check). Handle error by treating as invalid.
        *   Check range: `0 <= parsed_mode <= 1`. If out of range, print `"invalid\n"` and exit.
    *   **Call Helper:**
        *   `let result = fmt_fixed_point(parsed_value, parsed_mode);`
    *   **Handle Result:**
        *   If `result.is_none()`: Print `"invalid\n"` and exit 0. (Note: The helper already validated these ranges in step 1, so this branch technically shouldn't be taken if parsing was correct, but it satisfies the contract's requirement to treat `None` as invalid output).
    *   **Output Formatting:**
        *   Convert `result.unwrap()` (which is `i32`) to `f64`.
        *   Let `val = result.unwrap() as f64 / 100.0`.
        *   Print `"{:.2}\n"`, val`.

3.  **Order of Operations**
    *   Parsing must happen before helper call.
    *   Validation inside helper is the source of truth for `None` logic in verifier contexts, but `main` also validates CLI inputs. The contract implies `main` prints `invalid` for bad CLI args, while the helper returns `None`.

## Rust ownership and safety decisions

**Pointers and Allocations (C vs Rust):**
*   C uses `char *argv[]` and `strtol`. Rust uses `std::env::args()` which yields `String` ownership or references. No manual memory management required.
*   **No unsafe code needed.** The translation eliminates UB by using safe parsing and arithmetic.

**Integer Arithmetic:**
*   `value * 25`: Since `value` is checked to be in `-99..=99`, the max result is `99 * 25 = 2475` and min is `-2475`. This fits safely in `i32`. No overflow checks are strictly required for these bounds, but using standard `*` operator is safe.

**Floating Point:**
*   `val as f64 / 100.0`: Safe conversion from `i32` to `f64`. Division by `100.0` is exact for the range of hundredths generated here (integers up to ~2500 are exactly representable in double precision).

**Types:**
*   `mode` is `u8` in Rust interface. In `main`, parsing from CLI can accept `0` or `1`. Using `u8` matches the contract signature.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0:**
    *   Input: `4 0`
    *   Helper: `fmt_fixed_point(4, 0)` -> `Some(100)`.
    *   Output: `1.00` (4/4 = 1.00).
2.  **Valid Mode 1 (Repaired UB):**
    *   Input: `4 1`
    *   Helper: `fmt_fixed_point(4, 1)` -> `Some(100)`.
    *   Output: `1.00`.
3.  **Negative Value Mode 1:**
    *   Input: `-1 1`
    *   Helper: `fmt_fixed_point(-1, 1)` -> `Some(-25)`.
    *   Output: `-0.25`.
4.  **Boundary Value:**
    *   Input: `99 0`
    *   Helper: `Some(2475)`.
    *   Output: `24.75`.
    *   Input: `-99 0`
    *   Helper: `Some(-2475)`.
    *   Output: `-24.75`.
5.  **Out of Bounds Value:**
    *   Input: `100 0` -> CLI parsing rejects (range -99..=99). Output: `invalid`.
    *   Input: `98 0` called directly on helper with `value=100` -> Helper returns `None` -> `main` prints `invalid`.
6.  **Invalid Mode:**
    *   Input: `10 2` -> CLI parsing rejects (mode must be 0 or 1). Output: `invalid`.
    *   Helper called with `mode=2` -> Returns `None`.
7.  **Non-Integer Input:**
    *   Input: `abc 0` -> Parse error. Output: `invalid`.
8.  **Trailing Characters:**
    *   Input: `10x 0` -> Parse error (if using `from_str`) or range check fail? C's `strtol` checks `end != text && *end == '\0'`. Rust `from_str` rejects trailing chars by default. Output: `invalid`.
9.  **Arg Count:**
    *   Input: `10` -> Arg count error. Output: `invalid`.

**Verification Properties:**
*   Helper returns `None` for all `value` outside `-99..=99`.
*   Helper returns `None` for all `mode` outside `0, 1`.
*   Helper returns `Some(value * 25)` for valid inputs.
*   Output format is always exactly two decimal places.
*   Mode 1 output matches Mode 0 output for the same value (as per "repaired result" logic).
