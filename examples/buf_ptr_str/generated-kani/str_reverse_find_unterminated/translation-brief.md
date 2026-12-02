## Rust interface

**Public Contract Function:**
*   `pub fn str_reverse_find_unterminated(value: i32, mode: u8) -> Option<i32>`
    *   **Role:** The core logic. Called by `main` and exposed for Kani verification.
    *   **Preconditions (Internal):** Must check `value` in `-99..=99` and `mode` in `0u8, 1u8`. Return `None` if violated.
    *   **Postconditions:** Returns `Some(3)` for valid inputs.

**Main Entry Point:**
*   `fn main()`
    *   **Role:** CLI wrapper.
    *   **Responsibilities:** Parse `argv[1]` (value) and `argv[2]` (mode). Call the public helper. Print result or "invalid". Always exit 0.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments (`std::env::args`).
*   **Value Argument:** Base-10 integer, optional sign `+/-`. Range: `-99` to `99`. No whitespace allowed before or after digits within the token (handled by `strtol` logic equivalent).
*   **Mode Argument:** Base-10 integer. Values `0` or `1`.
*   **Error Handling:**
    *   If `argc != 3`, parse fails, or range checks fail: Output `invalid\n` to stdout. Exit status `0`. Empty stderr.
    *   Valid input: Output the computed integer followed by `\n` to stdout. Exit status `0`. Empty stderr.

**Repaired Behavior for Mode 1:**
*   The C source exhibits undefined behavior (UB) in mode 1 because it searches for a terminator that doesn't exist past index 3, potentially scanning uninitialized memory or hitting bounds issues depending on compiler/runtime.
*   **Contract Repair:** Regardless of the UB nature, the contract mandates that mode 1 returns `Some(3)` (same as mode 0). The implementation must explicitly return `3` for mode 1 without invoking unsafe logic or relying on potentially invalid buffer scans that might crash or vary across platforms.

**Output Format:**
*   Integer string representation + newline.

## Step-by-step implementation

1.  **CLI Argument Parsing (in `main`)**:
    *   Use `std::env::args()`. Collect into a vector or iterate.
    *   Check length == 3. If not, print `"invalid"` and return.
    *   Extract `argv[1]` and `argv[2]` as strings.

2.  **Integer Parsing Helper (internal to `main` or helper)**:
    *   Implement a safe parser equivalent to C's `parse_arg`.
    *   Check if the string is empty. If so, invalid.
    *   Allow optional leading `+` or `-`.
    *   Use `i32::from_str_radix` or manual digit accumulation with overflow checks (`saturating_add` or checked arithmetic) to prevent UB on valid-but-large strings.
    *   Verify that the entire string was consumed (no trailing characters). For i32 parsing, standard library methods handle sign and digits. Ensure no extra chars remain.
    *   Validate range: `value` must be `-99..=99`. `mode` must be `0u8` or `1u8`.
    *   If any check fails, return `None` or trigger the "invalid" print path in main.

3.  **Call Public Helper**:
    *   Call `str_reverse_find_unterminated(value, mode)`.

4.  **Inside `str_reverse_find_unterminated`**:
    *   **Validation:** Check `if !(-99..=99).contains(&value) || !(mode == 0 || mode == 1) { return None; }`.
    *   **Buffer Construction:** Create a byte array of length 5.
        *   `record[0] = b'A'`
        *   `record[1] = b':'`
        *   `record[2] = b'0' + (value.abs() % 10) as u8` (Note: `abs()` on `i32::MIN` is UB in C, but value is limited to `-99..=99`, so it's safe. In Rust, use `value.abs()` which panics on `MIN`, but since range is restricted, it's safe. Alternatively use `if value == i32::MIN { 0 } else { value.abs() }` just in case, though contract restricts input).
        *   `record[3] = b':'`
        *   `record[4]`: If `mode == 0`, `\0` (or `0u8`). If `mode == 1`, `'X'` (`b'X'`).
    *   **Search Logic**:
        *   The contract specifies using `.rposition()` on a known-length byte slice.
        *   Find the last occurrence of `:` in `record`.
        *   Since `record` is fixed size 5: indices are 0,1,2,3,4.
        *   Colons are at index 1 and 3.
        *   `.rposition(|&b| b == b':')` will return `Some(3)` because the colon at 3 is the last one.
    *   **Mode 1 Specificity**:
        *   Even though mode 1 puts `'X'` at index 4 (no null terminator), `.rposition()` on the fixed slice `[u8; 5]` works correctly because it operates on the slice bounds, not C-string semantics. It finds index 3.
        *   Return `Some(3)`.

5.  **Output in `main`**:
    *   If helper returns `Some(i)`, print `{i}\n`.
    *   If helper returns `None` (shouldn't happen if CLI validation passed, but good for safety), or if CLI parsing failed, print `"invalid\n"`.

## Rust ownership and safety decisions

*   **Slice vs String:** Use `[u8; 5]` directly on the stack. Avoid allocating a `String` for the record. This is safe, fast, and matches the fixed-size C array intent without risking buffer overruns.
*   **Bounds Safety:** Accessing `record[4]` is safe because the array is defined as length 5.
*   **Overflow:** The input validation in CLI ensures `value` is within `-99..=99`. `value.abs()` is safe for this range. The mode is validated to be 0 or 1.
*   **Terminator Handling:** Do not treat the buffer as a C-string (`&str` from `&[u]`). Treat it as `[u8]`. This avoids issues with embedded `\0` bytes being interpreted as end-of-string by string-aware APIs, ensuring we scan the full logical record.
*   **Trait Imports:** `std::env`, `std::process`, `std::str::FromStr`, `std::num::ParseIntError`.

## Boundary cases and verification

1.  **Valid Min/Max Value:** `value = -99`, `mode = 0` -> `Some(3)`.
    *   Exercises: Absolute value computation for negative, modulo logic.
2.  **Valid Min/Max Mode:** `value = 50`, `mode = 1` -> `Some(3)`.
    *   Exercises: Mode 1 branch, repaired behavior for UB path.
3.  **Out of Range Value:** `value = 100`, `mode = 0` -> `"invalid"`.
    *   Exercises: CLI validation bounds check.
4.  **Invalid Mode:** `value = 10`, `mode = 2` -> `"invalid"`.
    *   Exercises: Mode validation logic.
5.  **Missing Args:** `./program 10` -> `"invalid"`.
    *   Exercises: `argc != 3` check.
6.  **Non-numeric Arg:** `./program abc 0` -> `"invalid"`.
    *   Exercises: Parse error handling.
7.  **Empty String Input:** `./program "" 0` -> `"invalid"`.
    *   Exercises: Empty string parse check.

**Verification Properties:**
*   The helper must return `Some(3)` for all valid inputs defined by the contract (`-99..=99`, mode 0/1).
*   The helper must return `None` for invalid modes or out-of-range values, even if called directly by Kani.
*   The CLI must never exit with non-zero status.
*   The CLI must print "invalid" for any parse failure or validation failure.
