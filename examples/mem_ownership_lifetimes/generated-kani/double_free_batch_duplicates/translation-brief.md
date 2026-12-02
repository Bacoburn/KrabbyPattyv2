## Rust interface

**Public API:**
*   `pub fn double_free_batch_duplicates(value: i32, mode: u8) -> Option<i32>`
    *   Located at crate root (e.g., `lib.rs` or `main.rs`).
    *   **Mode Validation:** Reject if `mode != 0 && mode != 1`. Reject if `value < -99 || value > 99`. Return `None` in these cases.
    *   **Computation:**
        *   If `mode == 0`: `Some(2 * value + 1)`
        *   If `mode == 1`: `Some(2 * value)`

**CLI Entry Point (`main`):**
*   Parses `std::env::args()` for exactly two strings.
*   Converts to integers using the logic in `parse_arg` (adapted for Rust).
*   Calls `double_free_batch_duplicates`.
*   Outputs result or "invalid".

**Responsibility Breakdown:**
*   **Parsing:** In `main`. Validate base-10 format, range `-99..=99` for value, range `0..=1` for mode.
*   **Computation:** In `double_free_batch_duplicates`. No dynamic memory allocation is needed in Rust; the C logic is a simulation of pointer arithmetic and double-free behavior which maps to pure arithmetic here due to the "repaired" requirement.
*   **Synchronization:** None required (single-threaded).
*   **Output:** In `main`. Print to stdout with newline.

## Observable behavior

**Input Consumption:**
1.  **Arguments:** Reads `argv[1]` and `argv[2]`.
    *   Must be exactly 3 arguments (`argc == 3`). If not, print `invalid\n` and exit 0.
    *   Each argument is a string representing an integer.
    *   **Format Rules (from C `parse_arg`):**
        *   First char must be `+`, `-`, or digit `0-9`.
        *   Remaining chars must be digits `0-9`.
        *   No trailing whitespace allowed (strictly ends with `\0`).
    *   **Validation:**
        *   Value (`argv[1]`): Must be within `-99..=99` inclusive.
        *   Mode (`argv[2]`): Must be within `0..=1` inclusive.
    *   If parsing fails or range checks fail, print `invalid\n` and exit 0.

**Output:**
*   **Success (Valid Input):** Print the integer result of `double_free_batch_duplicates` followed by `\n`. Exit status 0.
*   **Invalid Input:** Print `invalid\n`. Exit status 0.
*   **Stderr:** Always empty.

**Exit Status:** Always 0.

**Specific Branches/Invariants:**
*   Mode 0: Result = `2 * value + 1`.
*   Mode 1: Result = `2 * value`. (C source has double-free UB here, but contract specifies the mathematical result).

## Step-by-step implementation

1.  **Implement `double_free_batch_duplicates`**:
    *   Input: `value: i32`, `mode: u8`.
    *   Check if `mode` is `0` or `1`. If not, return `None`.
    *   Check if `value < -99` or `value > 99`. If so, return `None`.
    *   Calculate `result`:
        ```rust
        let result = match mode {
            0 => 2i32 * value + 1,
            1 => 2i32 * value,
            _ => unreachable!(), // Already checked above
        };
        Some(result)
        ```
    *   *Note:* No memory allocation or pointer manipulation is needed in safe Rust because the contract defines a deterministic arithmetic result that "repairs" the undefined behavior. The "two entries referring to same allocation" logic from C is abstracted away as it doesn't affect the final integer sum in the repaired path.

2.  **Implement `parse_arg` helper (internal to main or private module)**:
    *   Input: `&str`, `min: i32`, `max: i32`.
    *   Check length. If empty, return `Err`.
    *   Check first character: if not `+`, `-`, or `0-9`, return `Err`.
    *   Iterate remaining characters. If any are not `0-9`, return `Err`.
    *   Parse string to `i64` using `str.parse::<i64>()`. If error, return `Err`.
    *   Check if parsed `i64` is within `[min, max]`. If so, cast to `i32` and return `Ok(parsed)`. Otherwise, return `Err`.
    *   *Refinement:* The C `strtol` allows overflow checking via `endptr`. In Rust, `parse::<i64>()` handles bounds for the type. We must manually clamp against `[min, max]` as specified in the contract.

3.  **Implement `main`**:
    *   Get arguments: `let args: Vec<String> = std::env::args().collect();`.
    *   Check `args.len() != 3`. If true, print `invalid\n` and return (exit 0).
    *   Call helper parse for `args[1]` with range `-99..=99`. Let this be `value_opt`.
    *   Call helper parse for `args[2]` with range `0..=1`. Let this be `mode_opt`.
    *   If either `value_opt` or `mode_opt` is `Err`, print `invalid\n` and return.
    *   Unwrap `value` (i32) and `mode` (u8, cast from i64).
    *   Call `double_free_batch_duplicates(value, mode)`.
    *   Match result:
        *   `Some(res)` -> print `{res}\n`.
        *   `None` -> print `invalid\n`.

## Rust ownership and safety decisions

*   **Memory Management:** The C code uses `malloc`/`free`. In Rust, we do not allocate heap memory for the values. The "entries" array is an abstraction for processing order which does not affect the final arithmetic result in the repaired contract.
*   **Data Types:**
    *   `value`: `i32`. Range checks prevent overflow during `2 * value + 1` because max input is 99 (`2*99+1 = 199`, well within i32). Min input is -99 (`2*-99 = -198`, well within i32).
    *   `mode`: `u8`. Converted from parsed string.
    *   Parsing intermediate: Use `i64` to safely parse the string before applying range constraints, avoiding any potential issues with parsing limits (though `-99..=99` fits in `i16`, `i32` is safer for generalization).
*   **Ownership:** All data is owned by local variables in `main`. No references need to outlive their scope. The helper function takes ownership of inputs (by value) and returns an `Option`.
*   **Error Representation:** Use `Option<i32>` for the helper return type as per contract. Use standard error handling or early returns in `main` for CLI argument parsing failures.

## Boundary cases and verification

**Test Cases:**

1.  **Valid Mode 0 (Positive):**
    *   Input: `"50 0"`
    *   Expected Output: `101\n` (`2*50+1`)
    *   Branch: `mode == 0`, `value > 0`.

2.  **Valid Mode 0 (Negative):**
    *   Input: `-50 0`
    *   Expected Output: `-99\n` (`2*-50+1`)
    *   Branch: `mode == 0`, `value < 0`.

3.  **Valid Mode 1 (Positive - Double-Free Repair):**
    *   Input: `"50 1"`
    *   Expected Output: `100\n` (`2*50`)
    *   Branch: `mode == 1`. Note: C has UB here, Rust returns defined result.

4.  **Valid Mode 1 (Negative):**
    *   Input: `-50 1`
    *   Expected Output: `-100\n` (`2*-50`)

5.  **Boundary Value 99:**
    *   Input: `"99 0"`
    *   Expected Output: `199\n`

6.  **Boundary Value -99:**
    *   Input: `"-99 0"`
    *   Expected Output: `-197\n` (`2*-99+1`)

7.  **Out of Range Value (High):**
    *   Input: `"100 0"`
    *   Expected Output: `invalid\n`
    *   Reason: `value > 99`.

8.  **Out of Range Value (Low):**
    *   Input: `"-100 0"`
    *   Expected Output: `invalid\n`
    *   Reason: `value < -99`.

9.  **Invalid Mode:**
    *   Input: `"50 2"`
    *   Expected Output: `invalid\n`
    *   Reason: `mode != 1 && mode != 0`.

10. **Missing Arguments:**
    *   Input: `"50"` (argc=2)
    *   Expected Output: `invalid\n`

11. **Non-numeric Argument:**
    *   Input: `"abc 0"`
    *   Expected Output: `invalid\n`

12. **Leading Sign Format:**
    *   Input: `"+50 0"`
    *   Expected Output: `101\n`
    *   Branch: First char is `+`, parsed correctly.

13. **Trailing Whitespace/Characters:**
    *   Input: `"50 0 "` (if passed as separate arg, but `argv[2]` is "0", this test case depends on shell behavior. If input string has trailing non-digit, e.g., `"50a 0"`, it fails).
    *   Example: `"50a 0"` -> `invalid\n`.

14. **Zero:**
    *   Input: `"0 0"`
    *   Expected Output: `1\n`
    *   Input: `"0 1"`
    *   Expected Output: `0\n`
