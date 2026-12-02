## Rust interface

The program exposes a single public helper and a `main` function.

*   **Public Helper**: `pub fn oob_window_sum(value: i32, mode: u8) -> Option<i32>`
    *   Called by `main` to compute the result.
    *   Returns `None` for invalid inputs or out-of-bounds access (mode 1).
    *   Returns `Some(sum)` for valid mode 0 computations.
*   **`main`**: Reads exactly two arguments (`VALUE`, `MODE`), parses them, calls `oob_window_sum`, and prints the result.

## Observable behavior

**Input:**
*   Exactly two command-line arguments: `argv[1]` (integer value) and `argv[2]` (mode).
*   **Format**: Base-10 integers, optional leading `+` or `-`, no whitespace, no trailing characters.
*   **Value Constraints**: Must be in `[-99, 99]`.
*   **Mode Constraints**: Must be `0` or `1`.

**Output:**
*   **Success/Invalid Input**: Prints a string followed by `\n` to stdout. Exit status `0`. Stderr is empty.
    *   If `oob_window_sum` returns `Some(n)`: Prints `n` (base-10) + `\n`.
    *   If `oob_window_sum` returns `None`, or if arguments are invalid: Prints `invalid` + `\n`.

**Failure/Edge Cases:**
*   **Invalid Args**: Wrong number of args, non-numeric chars, out-of-range numbers. Result: `invalid`.
*   **Mode 0 (Valid)**: Computes sum of two elements starting at `abs(value) % 3`.
    *   Indices: 0 -> `[2, 4]` (sum 6), 1 -> `[4, 6]` (sum 10), 2 -> `[6, 8]` (sum 14).
*   **Mode 1 (Invalid/OOB)**: C has undefined behavior here. Rust returns `None` -> prints `invalid`.

## Step-by-step implementation

1.  **Implement `oob_window_sum(value: i32, mode: u8) -> Option<i32>`**:
    *   **Check Mode**: If `mode != 0`, return `None`. This covers the C UB path safely.
    *   **Check Value Range**: If `!(-99..=99).contains(&value)`, return `None`.
    *   **Compute Index**:
        *   Calculate `abs_value = value.wrapping_abs()`. Since we verified `value` is in `-99..=99`, `wrapping_abs` is safe and equivalent to standard `abs`. Alternatively, use `if value < 0 { -value } else { value }`.
        *   Calculate `start = (abs_value % 3) as usize`.
        *   Note: `abs(value)` for `-99..=99` fits in `i32`. The remainder `% 3` yields `0, 1, or 2`.
    *   **Define Data**: `let readings = [2, 4, 6, 8];`
    *   **Slice Window**:
        *   We need a window of length 2 starting at `start`.
        *   Use `readings.get(start..start + 2)`.
        *   If the slice is out of bounds (which can happen if `start + 2 > 4`, i.e., `start` is 3 or more), `get` returns `None`.
        *   Given `start` is `0, 1, 2`:
            *   `start=0`: `0..2` -> valid.
            *   `start=1`: `1..3` -> valid.
            *   `start=2`: `2..4` -> valid.
        *   So for mode 0, this slice will always succeed because the max start is 2 and length is 2.
    *   **Sum**:
        *   Match the slice: `let [left, right] = slice else { return None; }`. (Though we know it's length 2 if `get` succeeds).
        *   Return `Some(left + right)`.

2.  **Implement `main()`**:
    *   **Arg Parsing**:
        *   Check `std::env::args().count() == 3`. If not, print "invalid", exit 0.
        *   Get `arg1` and `arg2`.
    *   **Parse Value (`arg1`)**:
        *   Implement a safe parser similar to C's `parse_arg`:
            *   Check first char is digit or +/- sign. If not, fail.
            *   Use `str.parse::<i32>()`. If error, fail.
            *   Check range `[-99, 99]`. If out of range, fail.
    *   **Parse Mode (`arg2`)**:
        *   Use `str.parse::<u8>()`. If error, fail.
        *   Check if mode is `0` or `1`. The C code allows parsing `0..=1` but the logic only cares about `0` vs non-`0`. The contract says input limits are `0..=1`. We should reject `>1` if we want to strictly match C's `parse_arg(min, max)` bounds.
    *   **Compute & Output**:
        *   Call `oob_window_sum(value, mode)`.
        *   If `Some(res)`, print `res`.
        *   If `None`, print "invalid".
        *   Print newline.
        *   Exit with code 0.

## Rust ownership and safety decisions

*   **Array Access**: The C code uses raw pointer arithmetic/indexing which causes UB in mode 1. In Rust, use slice indexing `.get()` or pattern matching on slices to safely handle bounds. This prevents OOB access entirely.
*   **Integer Overflow**: `value + right`? No, it's `left + right`. Both are elements of `[2, 4, 6, 8]`, so max sum is 14. No overflow risk for `i32`.
*   **Abs Value**: `i32::MIN.abs()` is UB in C and potentially panics in Rust if not handled. However, our input guard `(-99..=99)` ensures `value` is far from `i32::MIN`, so standard `abs()` or manual negation is safe.
*   **Parsing**: Use `str.parse::<T>()` for robust parsing instead of manual char-by-char logic, but validate length and range explicitly to match C's strictness.

## Boundary cases and verification

1.  **Value `-99`, Mode `0`**:
    *   `abs(-99) % 3 = 99 % 3 = 0`.
    *   Start index 0. Slice `[2, 4]`. Sum `6`.
    *   Output: `6\n`.
2.  **Value `98`, Mode `0`**:
    *   `abs(98) % 3 = 2`.
    *   Start index 2. Slice `[6, 8]`. Sum `14`.
    *   Output: `14\n`.
3.  **Value `100`, Mode `0`**:
    *   Out of range `[-99, 99]`.
    *   Output: `invalid\n`.
4.  **Mode `1` (Any value)**:
    *   C has UB. Rust returns `None`.
    *   Output: `invalid\n`.
5.  **Value `2`, Mode `0`**:
    *   `abs(2) % 3 = 2`.
    *   Start index 2. Slice `[6, 8]`. Sum `14`.
    *   Output: `14\n`.
6.  **Missing Arguments**:
    *   Output: `invalid\n`.
7.  **Invalid String Argument (e.g., "abc")**:
    *   Output: `invalid\n`.
