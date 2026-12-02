## Rust interface

**Public Helper (Crate Root):**
```rust
pub fn null_nested_field(value: i32, mode: u8) -> Option<i32>
```
*   **Call Site:** `main` calls this function to compute the result.
*   **Roles:**
    *   **Parsing:** Handled in `main` via `std::env::args`.
    *   **Validation:** `null_nested_field` must reject inputs outside `-99..=99` and modes other than `0` or `1` by returning `None`.
    *   **Computation:** Inside `null_nested_field`. Mode 0 returns `value - 4`. Mode 1 returns `None` (repaired UB).
    *   **Output:** Handled in `main` via `println!` or `eprintln!`/stdout.

**No other public APIs are required.** The helper is the sole logic unit.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments from `argv[1]` and `argv[2]`.
*   `argc` must be 3. If `argc != 3`, output `invalid\n` (exit 0).
*   Each argument is parsed as a base-10 integer:
    *   Optional leading `+` or `-`.
    *   No whitespace inside the number.
    *   No trailing characters allowed after the number.
*   **Value Constraints:** First arg must be in range `-99..=99`.
*   **Mode Constraints:** Second arg must be in range `0..=1`.

**Output Behavior:**
*   **Success (Valid input):** Prints the integer result of `null_nested_field(value, mode)` followed by `\n`. Exit status 0.
    *   If `mode == 0`: Result is `value - 4`. Note: Since `value` is within `-99..=99`, `value - 4` fits in `i32` and never underflows/overflows standard ranges for these bounds.
    *   If `mode == 1`: Result is `None`. Prints `invalid\n`. Exit status 0. (This is the **repaired** behavior for the C undefined path).
*   **Failure (Invalid input):** Prints `invalid\n` to stdout. Exit status 0.
    *   Triggers if: Wrong arg count, parsing fails (non-digit/non-sign chars), value out of bounds, mode out of bounds.

**Stderr:**
*   Empty in all cases.

## Step-by-step implementation

1.  **Implement `null_nested_field(value: i32, mode: u8) -> Option<i32>`**:
    *   **Validation Step:** Check if `value` is strictly within `-99..=99`. If not, return `None`.
    *   **Validation Step:** Check if `mode` is exactly `0` or `1`. If not (i.e., mode >= 2), return `None`.
    *   **Branching:**
        *   If `mode == 1`: Return `None`. This repairs the C UB where `session.settings` is `NULL` and dereferenced.
        *   If `mode == 0`:
            *   Simulate the "session" structure existence. The contract states: "An existing session is treated as proof that its optional settings are present."
            *   Apply adjustment `-4`.
            *   Compute `result = value.checked_sub(4)`. Given the validation in step 1 (`-99..=99`), this subtraction will never underflow an `i32`.
            *   Return `Some(result)`.

2.  **Implement `main`**:
    *   Retrieve arguments via `std::env::args().collect::<Vec<String>>()`.
    *   Check length. If length != 3, print `"invalid\n"` and exit with code 0.
    *   Extract `argv[1]` (value_str) and `argv[2]` (mode_str).
    *   **Parse Value:**
        *   Call a helper or manual logic to parse `value_str`.
        *   Must handle optional sign (`+`/`-`) followed by digits.
        *   Reject if empty, non-digit/non-sign characters present, or if `endptr` indicates trailing garbage (though `u8::from_str_radix` etc might be simpler, the C logic is specific: `strtol`).
        *   Use a robust parsing approach: Check for optional sign, parse remaining chars as digits. Ensure no extra chars exist after the number.
        *   Convert to `i32`. Verify it is within `-99..=99`. If out of bounds, print `"invalid\n"` and exit 0.
    *   **Parse Mode:**
        *   Parse `mode_str` similarly (must be `0` or `1`).
        *   Reject if not exactly "0" or "1". (Note: C code allows signs, but range is 0-1, so `+1`, `-0` etc are valid by C logic if they fit. Rust should mimic this: parse signed int, check bounds 0-1).
        *   Convert to `u8`. If not 0 or 1, print `"invalid\n"` and exit 0.
    *   **Compute:** Call `null_nested_field(value_i32, mode_u8)`.
    *   **Output:**
        *   If `Some(val)`, print `"{val}\n"`.
        *   If `None`, print `"invalid\n"`.
        *   Exit with code 0.

**Key Logic for Parsing (to match C `parse_arg`):**
The C `parse_arg` checks:
1. First char is `+`, `-`, or digit.
2. `strtol` succeeds and consumes all chars (`*end == '\0'`).
3. Result within bounds.

In Rust, you can use `str.parse::<i32>()` but it allows whitespace trimming? No, `FromStr` for i32 does not trim trailing whitespace. However, it is stricter about format. To exactly match C's `strtol` behavior on edge cases (like overflow producing MAX/MIN vs error), manual parsing or careful use of `str.parse()` with bounds checking is preferred. Given the narrow range (-99 to 99 and 0-1), `str.parse::<i32>()` followed by a check that the string has no non-digit/non-sign content is sufficient, but ensuring *exact* string consumption is critical.

Simpler approach for `main`:
Use `std::env::args()`.
Check length == 3.
Let `s1 = args[1]`, `s2 = args[2]`.
Helper `parse_int_clamped(text, min, max): Option<i32>`:
1. If text is empty, return None.
2. Check first char is sign or digit.
3. Parse rest as digits. Combine.
4. Check if parsed value equals original string interpretation (to avoid trailing junk issues like "10abc"). *Actually*, C's `strtol` with `endptr != text` and `*end == '\0'` ensures no trailing chars. So in Rust, we must ensure the *entire* string is a valid integer representation.
   - E.g., `" 1"` fails (leading space). `"1 "` fails (trailing space). `"1a"` fails.
   - `s1.parse::<i32>().ok()` might fail on leading zeros? No, Rust allows them.
   - The C code allows `+` and `-`.
   - So: `if let Ok(val) = s1.parse::<i32>() { ... }` is *almost* right, but `s1.parse::<i32>()` in Rust does not allow trailing whitespace? It doesn't matter because the input is from CLI argv which are stripped of surrounding shell quotes but not internal spaces. Wait, C's `strtol` stops at non-digit. So `10abc` returns 10 and `end` points to 'a'. The C code checks `*end != '\0'`. So `10abc` is **invalid** in C.
   - Rust's `parse::<i32>()` will fail on `10abc`. So direct `parse()` is safe *if* it rejects non-integer suffixes. It does.
   - Does `parse()` accept `+10`? Yes. `-10`? Yes.
   - Does `parse()` accept `10 ` (trailing space)? No, it returns error.
   - So `s.parse::<i32>()` is a safe equivalent for the C logic provided `strtol` behavior on these simple cases matches Rust's parser for valid inputs.

**Revised Main Logic:**
1. Check argc == 3. Else "invalid", exit 0.
2. Let `v_str = argv[1]`, `m_str = argv[2]`.
3. Attempt `value: i32 = v_str.parse::<i32>()`. If err, "invalid", exit 0.
4. If `value < -99 || value > 99`, "invalid", exit 0.
5. Attempt `mode: u8 = m_str.parse::<u8>()`? No, mode can be signed in C logic (range 0-1, but sign allowed). But u8 is 0-255. If we parse as i32 first:
   Let `mode_val: i32 = m_str.parse::<i32>()`. If err, "invalid", exit 0.
6. If `mode_val < 0 || mode_val > 1`, "invalid", exit 0.
7. Convert `mode_val` to `u8` (safe because 0 or 1).
8. Call `null_nested_field(value, mode_u8)`.
9. Print result or "invalid".

## Rust ownership and safety decisions

*   **Pointers/Allocations:** None in the safe implementation. The C struct `session` with a pointer `settings` is abstracted away by the `Option<i32>` return type and direct computation logic in Mode 0.
*   **Null Safety:** The "missing settings" case (Mode 1) which causes UB in C (dereferencing NULL) is mapped to returning `None`. No raw pointers or unsafe code are needed.
*   **Type Choices:**
    *   `i32` for value: Matches C `int` and prevents overflow during `-4` adjustment within the validated range.
    *   `u8` for mode: Matches C usage after validation to 0/1.
    *   `Option<i32>`: Represents the presence (`Some`) or absence/rejection (`None`) of a result.
*   **Bounds Checking:** Explicit checks in `null_nested_field` and `main` ensure all arithmetic is defined. The `-4` adjustment is safe because `value >= -99`, so `value - 4 >= -103`, well within `i32::MIN`.

## Boundary cases and verification

| Input (Value, Mode) | Expected Output | Branch/Invariant Exercised |
| :--- | :--- | :--- |
| `50 0` | `46\n` | Mode 0, valid range, normal computation. |
| `-99 0` | `-103\n` | Mode 0, lower bound of value. |
| `99 0` | `95\n` | Mode 0, upper bound of value. |
| `50 1` | `invalid\n` | Mode 1 repair (was UB in C). Returns None. |
| `50 2` | `invalid\n` | Invalid mode (>=2). Rejected by validation. |
| `100 0` | `invalid\n` | Value > 99. Rejected by validation. |
| `-100 0` | `invalid\n` | Value < -99. Rejected by validation. |
| `50 -1` | `invalid\n` | Mode < 0. Rejected. |
| `abc 0` | `invalid\n` | Non-numeric value. Parsing fails. |
| `50 abc` | `invalid\n` | Non-numeric mode. Parsing fails. |
| `+50 01` | `46\n` | Sign handling for value and mode. |
| `-50 -1` | `invalid\n` | Negative value, negative mode (out of 0..1). |
| `50 0 ` (trailing space in arg) | *Depends on shell* -> If argv contains `"50 0 "`, C `strtol` stops at space, `end!=\0`, so invalid. Rust `parse::<i32>()` fails on trailing space? No, `parse` on `" "` fails. But if the arg is literally `50 0` (with space), it's two args. The contract says "no whitespace". So `argv[1]` won't have internal spaces from C's perspective if we assume standard splitting. Wait, C `strtol` handles leading whitespace? No, the code checks `*text != '+' && ...` immediately. So leading whitespace makes it invalid. Rust `parse` also rejects leading whitespace. Consistent. |

**Verification Properties:**
1.  `null_nested_field(-99, 0)` is `-103`.
2.  `null_nested_field(99, 0)` is `95`.
3.  `null_nested_field(x, 1)` is `None` for all `x`.
4.  `null_nested_field(x, y)` is `None` if `y < 0` or `y > 1` (when cast from u8, effectively `y >= 2`).
5.  `null_nested_field(x, 0)` is `None` if `x < -99` or `x > 99`.
