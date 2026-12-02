## Rust interface

**Public Helper:**
```rust
pub fn fmt_string_pointer(value: i32, mode: u8) -> Option<bool>
```

**Main Program Logic:**
The `main` function (or equivalent entry point) must:
1.  Parse exactly two command-line arguments (`VALUE`, `MODE`) as base-10 integers.
2.  Validate that `VALUE` is in `-99..=99` and `MODE` is `0` or `1`.
3.  Call `fmt_string_pointer(value, mode)`.
4.  If the helper returns `None`, print `"invalid\n"` to stdout.
5.  If the helper returns `Some(bool)`:
    *   If `true`, print `"low\n"`.
    *   If `false`, print `"high\n"`.
6.  Exit with status `0` in all cases. No output to `stderr`.

## Observable behavior

**Input Consumption:**
*   **Source:** Command-line arguments (`argv[1]`, `argv[2]`).
*   **Format:** Base-10 integers.
    *   Optional leading sign (`+` or `-`).
    *   Must consist entirely of digits after the optional sign.
    *   No whitespace allowed within the number string.
    *   `endptr` in C logic maps to ensuring the entire string is consumed (`*end == '\0'`).

**Validation Limits:**
*   `value`: `-99 <= value <= 99`.
*   `mode`: `mode == 0` or `mode == 1`. Any other `u8` value (including those > 1) is invalid.

**Output Behavior:**
*   **Success (`Some(bool)`):**
    *   `true` -> `"low\n"`
    *   `false` -> `"high\n"`
*   **Invalid Arguments / Rejection (`None`):**
    *   Output: `"invalid\n"`
    *   Exit Status: `0`
    *   Stderr: Empty

**Failure Modes:**
1.  Wrong number of arguments (argc != 3).
2.  Non-integer format in either argument (leading non-digit/non-sign, trailing characters).
3.  Integer out of range for `value` (< -99 or > 99).
4.  `mode` not 0 or 1.

**Undefined Behavior Repair:**
*   In C, `mode == 1` calls `printf("%c\n", label)`, passing a pointer (`const char *`) to `%c` (which expects an `int`). This is UB.
*   The Rust contract mandates that **both** mode 0 and mode 1 return the same logical result: `Some(value < 0)`.
*   Consequently, the output for mode 1 becomes deterministic: `"low\n"` if `value < 0`, else `"high\n"`.

## Step-by-step implementation

1.  **Implement `fmt_string_pointer`**:
    *   **Precondition Check:** If `value < -99` or `value > 99`, return `None`.
    *   **Mode Check:** If `mode != 0` and `mode != 1`, return `None`.
    *   **Computation:** Compute `result = value < 0`.
    *   **Return:** Return `Some(result)`.
    *   *Note:* The order of checks (range first, then mode) is not strictly enforced by the contract for correctness, but consistency is good. The key is that *both* conditions must pass to return `Some`.

2.  **Implement CLI Parsing**:
    *   Access `std::env::args()`.
    *   Check `args.len() == 3` (excluding program name). If not, print `"invalid\n"` and exit 0.
    *   Iterate over the first two arguments after the program name.
    *   For each string argument:
        *   Handle optional leading sign:
            *   If starts with `+` or `-`, strip it for parsing, but note the sign (though `i32::from_str_radix` or `parse()` handles signs).
            *   Actually, simpler: Try to parse directly using `str::parse::<i32>()`. However, we must reject strings that aren't valid integers (e.g., "10abc").
            *   Use a manual parser or check with `from_str_radix` and verify the string is fully consumed.
            *   **Manual Parse Logic (mirroring C):**
                1.  Check if first char is `+`, `-`, or digit (`0..=9`). If not, invalid.
                2.  Use `i32::from_str_radix`? No, that doesn't handle the sign prefix check strictly against the C logic which rejects "++1".
                3.  **Robust Parse:**
                    *   Check `starts_with('+')`, `starts_with('-')`, or `is_ascii_digit()`. If not, return invalid.
                    *   Use `i32::from_str_radix`? No, `parse()` is safest if we trust it rejects garbage. But we need to reject "10a".
                    *   Use `s.parse::<i32>().ok()` AND ensure no trailing characters.
                    *   Better: Implement a simple parser:
                        ```rust
                        fn parse_int(s: &str) -> Option<i32> {
                            if s.is_empty() { return None; }
                            let mut iter = s.chars();
                            let sign = match iter.next()? {
                                '+' => 1,
                                '-' => -1,
                                c if (b'0'..=b'9').contains(&(c as u8)) => 1,
                                _ => return None, // Invalid first char
                            };
                            // If first char was +/-, ensure rest are digits.
                            // If first char was digit, sign is already set.
                            let mut val = iter.as_str().parse::<i32>().ok()?; 
                            // Wait, this is tricky. Let's stick to the C logic strictly.
                            
                            // Simpler: Use s.parse::<i32>() then check if it fails?
                            // No, "10a" might parse as 10 in some lenient contexts, but i32::from_str_radix rejects non-digits.
                            // "10a".parse::<i32>() returns Err.
                            
                            // Let's use the standard parse but validate chars first to match C's early rejection of bad prefixes?
                            // C rejects non-digit/non-sign as first char. It allows "+10". It rejects "10 ".
                            
                            let mut num_iter = s.chars();
                            let first = num_iter.next().ok_or(None)?; // Syntax error in thought, just logic
                            
                            if !matches!(first, '+' | '-' | '0'..='9') {
                                return None;
                            }
                            
                            match s.parse::<i32>() {
                                Ok(v) => Some(v),
                                Err(_) => None,
                            }
                        }
                        ```
                    *   Actually, `s.parse::<i32>()` in Rust handles `" -1 "` as error (whitespace). It handles `"+10"` as 10. It handles `"10a"` as error. This matches the C behavior effectively for integers. The only edge case is leading whitespace which C rejects via `strtol`'s `endptr` check against the start. Since we require no whitespace, standard parse is sufficient *if* we verify it didn't leave anything? No, `parse` consumes the whole string for integers.
                    *   **Refinement:** `s.parse::<i32>().ok()` is sufficient provided we don't allow extra arguments or partial matches elsewhere. The C code uses `strtol` which stops at first non-digit if not hex? No, `strtol` with base 10 stops at first non-digit. But the C code checks `*end != '\0'`. So "10a" is invalid. Rust's `parse::<i32>()` also fails on "10a".
                    *   **Conclusion:** Use `s.parse::<i32>().ok()` for both args.

3.  **Validation**:
    *   If either parse fails, print `"invalid\n"` and exit 0.
    *   Check `value` bounds: `if value < -99 || value > 99`. If so, print `"invalid\n"` and exit 0.
    *   Check `mode` bounds: Cast `mode` from parsed `i32` to `u8`. If the parsed `i32` was not 0 or 1, reject. Specifically: `if mode < 0 || mode > 1 { print invalid... }`.

4.  **Call Helper**:
    *   Let `result = fmt_string_pointer(value, mode)`.

5.  **Output**:
    *   If `result.is_none()`: print `"invalid\n"`.
    *   Else:
        *   Let `val = result.unwrap()`.
        *   If `val` is `true`, print `"low\n"`.
        *   Else, print `"high\n"`.

6.  **Exit**:
    *   Return `Ok(())` or exit code 0.

## Rust ownership and safety decisions

*   **Inputs:** Command line arguments are owned `String`s (owned by the process lifetime). We borrow them as `&str` for parsing. No long-lived references needed.
*   **Allocations:** Standard library parsers allocate nothing significant.
*   **Types:**
    *   `value`: `i32`. Rust's `i32` is guaranteed two's complement and no overflow wrapping during comparison `value < 0`.
    *   `mode`: `u8`. We parse into `i32` first to check range, then convert to `u8`. This avoids underflow/overflow issues with direct u8 parsing of negative signs if we parsed as unsigned.
*   **Safety:**
    *   The C code relies on pointer casting UB in mode 1. Rust's `Option<bool>` explicitly models the "valid result" vs "invalid/rejected" state, avoiding any need for uninitialized memory or invalid pointer dereferences.
    *   Bounds checking: Explicit checks for `-99..=99` and `0..=1` ensure no out-of-bounds logic in a hypothetical array (though none exists here, it ensures deterministic behavior).
*   **Traits:**
    *   `std::fmt::Display` for printing.
    *   `std::str::FromStr` for parsing.

## Boundary cases and verification

1.  **Value Boundaries**:
    *   Input: `99 0` -> `Some(false)` (99 < 0 is false) -> `"high\n"`.
    *   Input: `98 0` -> `Some(false)` -> `"high\n"`.
    *   Input: `-99 0` -> `Some(true)` (-99 < 0 is true) -> `"low\n"`.
    *   Input: `-100 0` -> `None` (out of bounds) -> `"invalid\n"`.
    *   Input: `100 0` -> `None` (out of bounds) -> `"invalid\n"`.

2.  **Mode Boundaries**:
    *   Input: `50 0` -> `Some(false)` -> `"high\n"`.
    *   Input: `50 1` -> `Some(false)` (Repaired UB, acts like mode 0) -> `"high\n"`.
    *   Input: `50 2` -> `None` (invalid mode) -> `"invalid\n"`.
    *   Input: `50 255` -> `None` -> `"invalid\n"`.

3.  **Input Format**:
    *   Input: `+10 0` -> `Some(false)` -> `"high\n"`. (C allows `+`).
    *   Input: `-10 0` -> `Some(true)` -> `"low\n"`.
    *   Input: `10 0` -> `Some(false)` -> `"high\n"`.
    *   Input: `10a 0` -> Parse fails (`parse::<i32>` returns Err) -> `"invalid\n"`.
    *   Input: `10 0a` -> Parse fails -> `"invalid\n"`.
    *   Input: ` 10 0` -> Parse fails (leading space) -> `"invalid\n"`.
    *   Input: `10 0 ` -> Parse of second arg might fail or succeed depending on `args()` behavior. `std::env::args()` returns exact strings. "0 " parsed as `i32` fails in Rust. -> `"invalid\n"`. Matches C (`strtol` sees '0', ends at space, `*end != '\0'` is true).

4.  **Argument Count**:
    *   Input: `10` (argc=2) -> Print `"invalid\n"` -> Exit 0.
    *   Input: `10 0 extra` (argc=4) -> Print `"invalid\n"` -> Exit 0.

5.  **UB Repair Verification**:
    *   Ensure mode 1 does not panic or produce garbage. It must behave exactly like the comparison `value < 0`.
    *   Test: `arg: "-5 1"`. Output: `"low\n"`.
