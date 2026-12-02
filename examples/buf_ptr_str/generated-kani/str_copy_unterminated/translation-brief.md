## Rust interface

```rust
pub fn str_copy_unterminated(value: i32, mode: u8) -> Option<i32>
```

**Call Structure:**
*   `main` (or equivalent entry point) parses `VALUE` and `MODE` from command-line arguments.
*   `main` calls `str_copy_unterminated`.
*   If `str_copy_unterminated` returns `Some(n)`, print `n` followed by a newline.
*   If `str_copy_unterminated` returns `None`, or if parsing fails, print `invalid` followed by a newline.
*   Exit status: `0` for all paths (success, invalid input, runtime logic rejection).
*   Stderr: Empty.

**Responsibility Split:**
*   **Parsing/Validation:** Handled in the caller (`main`) before calling the helper. The helper assumes valid types but performs internal range checks as per contract.
*   **Computation:** Inside `str_copy_unterminated`.
*   **Output:** In the caller, based on the `Option` result.

## Observable behavior

**Input Consumption:**
1.  Expect exactly 2 command-line arguments (`argv[1]`, `argv[2]`).
2.  Parse `argv[1]` as a signed base-10 integer (`VALUE`). Allowed range: `-99` to `99`. Leading `+` or `-` is permitted. No whitespace allowed inside the number string, and no trailing characters allowed (other than terminator).
3.  Parse `argv[2]` as a signed base-10 integer (`MODE`). Allowed range: `0` to `1`. Same formatting constraints as above.
4.  If argument count is not 3, or either parse fails (invalid format, out of bounds), the program prints `invalid\n` and exits with status 0.

**Helper Logic (`str_copy_unterminated`):**
*   **Validation:** Immediately check if `value` is in `-99..=99`. If not, return `None`.
*   **Mode Check:** Immediately check if `mode` is `0` or `1`. If not (e.g., 2, 255), return `None`.
*   **Computation:**
    1.  Compute `abs_value = value.abs() as u32`.
    2.  Calculate leading digit: `digit = abs_value % 10`.
    3.  Construct the logical bytes for the "string": `[b'0' + digit, b'4', b'2']`. Note: These are byte values corresponding to ASCII characters `'0'+digit`, `'4'`, `'2'`.
    4.  **Mode 0:** Simulate copying a *terminated* string of length 3 (plus null). The "copy" result is just the first byte. Return `Some(digit as i32)`.
    5.  **Mode 1:** Simulate copying an *unterminated* sequence of 3 bytes. The C code accesses `copy[0]` which corresponds to `digits[0]`. In safe Rust, we simulate this by explicitly accessing the first element of the constructed byte array without relying on a null terminator for bounds checking (since we know the length is fixed at 3). Return `Some(digit as i32)`.
    *   *Note:* The contract states "Return the copied leading digit". The C code returns `copy[0] - '0'`, which is exactly `digit`.

**Output:**
*   Success: `<integer>\n`
*   Invalid/Rejection: `invalid\n`
*   Exit Status: Always `0`.

## Step-by-step implementation

1.  **Parse Arguments in `main`:**
    *   Check `std::env::args().count() == 3`. If false, print `invalid\n`, return `0`.
    *   Iterate through args starting from index 1.
    *   For each arg, use `parse_i32` logic:
        *   Check if the string is empty. If so, fail.
        *   Parse prefix: if starts with `+` or `-`, store sign and substring from index 1; else sign is positive, substring is full.
        *   Check if remaining substring is empty (e.g., just `+` or `-`). If so, fail.
        *   Check if all chars in substring are digits (`'0'..='9'`). If not, fail.
        *   Parse digits to `u32`. If it exceeds `i32::MAX` (though limits are small here), handle appropriately. Given the contract limits `-99..=99`, we can parse as `i32` directly or use `strtol`-like logic.
        *   Apply sign.
        *   Check if the resulting integer is within the specific range for that arg (`-99..=99` for value, `0..=1` for mode). If out of bounds, fail.
    *   If any parsing step fails, print `invalid\n`, return `0`.

2.  **Call Helper:**
    *   Call `str_copy_unterminated(value, mode)`.

3.  **Handle Helper Result:**
    *   If `Some(digit)`, print `digit\n`.
    *   If `None`, print `invalid\n`.

4.  **Implement `str_copy_unterminated`:**
    *   **Pre-condition Check 1:** If `value < -99` or `value > 99`, return `None`.
    *   **Pre-condition Check 2:** If `mode != 0 && mode != 1`, return `None`.
    *   **Computation:**
        *   Let `abs_val = value.unsigned_abs()` (or manual absolute calculation handling `i32::MIN` if necessary, though `-99..=99` doesn't include `MIN`).
        *   Let `digit = (abs_val % 10) as u8`.
        *   The "leading digit" is `digit`.
        *   Construct the byte array: `let digits = [b'0' + digit, b'4', b'2'];`
        *   In **Mode 0**, we conceptually copy a null-terminated string. We can simulate this by creating a buffer with a null terminator if needed, but since we only access index 0, it's simpler to just note the semantic difference doesn't affect the output here. However, to strictly follow "Copy the known byte length into an array... and read the leading digit by index", we can just define the array of size 3 for mode 1 (unterminated) or 4 (terminated with null) for mode 0.
        *   For Mode 1 (undefined behavior in C, repaired in Rust): We must ensure no out-of-bounds access occurs. Since we know the length is 3, we can safely index `[0]`.
        *   Return `Some(digit as i32)`.

## Rust ownership and safety decisions

*   **Pointers/Buffers:** The C code uses `char copy[4]`. In Rust, this maps to a fixed-size array `[u8; 4]` or `[u8; 3]` depending on the mode simulation.
    *   For Mode 0: `let mut copy = [0u8; 4]; copy[..3].copy_from_slice(&digits_with_null);` (where `digits_with_null` is `[b'0'+d, b'4', b'2', 0]`). Accessing `copy[0]` is safe.
    *   For Mode 1: `let digits = [b'0'+d, b'4', b'2'];` (size 3). Accessing `digits[0]` is safe because we verified the length and index. The C code has UB here, but Rust requires bounds safety. The contract asks us to "read the leading digit by index". We explicitly construct the array of known size 3 and access `[0]`.
*   **Allocations:** No dynamic allocation needed. Fixed-size stack arrays suffice.
*   **Sign Conversion:** `value.abs()` can panic on `i32::MIN` in older Rust, or return `u32` in newer via `unsigned_abs()`. Since the range is `-99..=99`, `value` is never `i32::MIN`. Using `value.unsigned_abs()` is safe and idiomatic.
*   **Bounds Checks:** The helper performs explicit bounds checks for `value` and `mode` as per contract. The CLI parsing performs explicit range checks for the specific limits `-99..=99` and `0..=1`.

## Boundary cases and verification

1.  **Value = -99, Mode = 0:**
    *   `abs(-99) = 99`. `99 % 10 = 9`. Digit `'9'`. Returns `Some(9)`. Output: `9\n`.
2.  **Value = 99, Mode = 1:**
    *   `abs(99) = 99`. `99 % 10 = 9`. Digit `'9'`. Returns `Some(9)`. Output: `9\n`.
3.  **Value = 0, Mode = 0:**
    *   `abs(0) = 0`. `0 % 10 = 0`. Digit `'0'`. Returns `Some(0)`. Output: `0\n`.
4.  **Value = 5, Mode = 2:**
    *   Helper check fails (`mode != 0 && mode != 1`). Returns `None`. CLI prints `invalid\n`.
5.  **Value = 100, Mode = 0:**
    *   CLI parsing fails (out of bounds `-99..=99`). Prints `invalid\n`.
6.  **Mode = -1 (if parsed as signed):**
    *   CLI parsing for mode range `0..=1` fails. Prints `invalid\n`.
7.  **Empty Arguments:** `./program "" "0"` -> Parse fails (empty string check). Prints `invalid\n`.
8.  **Extra Arguments:** `./program "0" "0" "0"` -> Arg count check fails. Prints `invalid\n`.
9.  **Non-numeric Args:** `./program "a" "0"` -> Parse fails. Prints `invalid\n`.

**Verification Properties:**
*   The helper returns `None` for any `value` outside `-99..=99`.
*   The helper returns `None` for any `mode` outside `{0, 1}`.
*   For valid inputs, the output is `abs(value) % 10`.
*   Mode 1 (unterminated) does not cause panics or UB in Rust; it behaves identically to Mode 0 in terms of output because we only access index 0, and the first byte is correctly constructed before the "copy".
