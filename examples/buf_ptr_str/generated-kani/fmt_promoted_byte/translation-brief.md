## Rust interface

```rust
pub fn fmt_promoted_byte(value: i32, mode: u8) -> Option<u8>
```

**Call Sites:**
1.  **`main`**: Must call `fmt_promoted_byte`. It receives exactly two command-line arguments (`argv[1]`, `argv[2]`).
    *   Parses `argv[1]` into `i32`. If parsing fails or out of bounds, prints "invalid\n" and exits 0.
    *   Parses `argv[2]` into `u8`. If parsing fails or out of bounds (must be 0 or 1), prints "invalid\n" and exits 0.
    *   Calls `fmt_promoted_byte(value, mode)`.
    *   If `None`, prints "invalid\n" and exits 0.
    *   If `Some(byte)`, converts to `char` using `char::from(byte as u32)` (or similar valid conversion), prints the character followed by `\n`, and exits 0.
2.  **Helper Logic Placement**:
    *   **Validation**: Inside `fmt_promoted_byte` before computation.
    *   **Computation**: Absolute value calculation, modulo arithmetic, ASCII base addition inside `fmt_promoted_byte`.
    *   **Output**: In `main`, handling the `Option<u8>` return.

## Observable behavior

**Input Consumption:**
*   **Arguments**: Exactly 2 arguments (`argc == 3`).
*   **Parsing**: Base-10 integers. Allowed leading signs `+` or `-`. No whitespace inside the number string. Strict termination: no trailing characters allowed (the C `parse_arg` checks `*end != '\0'`).
*   **Range Constraints**:
    *   `VALUE`: Must be within `-99..=99` (inclusive).
    *   `MODE`: Must be exactly `0` or `1`.

**Output Specifications:**
*   **Success Path**:
    *   Output: A single ASCII character followed by a newline (`\n`).
    *   Character Calculation: `'A' + abs(value) % 26`.
        *   Example: `value = 0` -> `'A'`, `value = 1` -> `'B'`, `value = 25` -> `'Z'`, `value = 26` -> `'A'`, `value = -1` -> `'B'`.
    *   Exit Status: `0`.
    *   Stderr: Empty.
*   **Failure Path (Invalid Arguments)**:
    *   Output: The string `"invalid\n"`.
    *   Exit Status: `0`.
    *   Stderr: Empty.
    *   Triggers: Wrong arg count, non-integer format, trailing chars, out of range values, invalid mode (>1).

**Repaired Behavior for Mode 1:**
*   The C code calls `printf("%f\n", letter)` where `letter` is an `int` (promoted from `unsigned char`). This is undefined behavior because `%f` expects a `double`.
*   **Rust Contract Requirement**: Treat mode `1` as valid. It must produce the same output as mode `0`: the ASCII character computed from `abs(value) % 26`, followed by `\n`.
*   Therefore, both mode `0` and mode `1` result in printing the calculated letter.

## Step-by-step implementation

1.  **Implement `fmt_promoted_byte`**:
    *   **Input Check 1**: If `value < -99` or `value > 99`, return `None`.
    *   **Input Check 2**: If `mode != 0` and `mode != 1`, return `None`.
    *   **Computation**:
        *   Compute `abs_val`: Use `value.unsigned_abs()` (available in Rust 1.51+) or manual check if compatibility with older versions is strictly required (though 2021 implies modern std). Let's use `i32::unsigned_abs`.
        *   Compute `rem`: `let rem = abs_val % 26u32;`
        *   Compute base: `let base = b'A';` (byte literal) or `'A' as u8`.
        *   Compute result byte: `let byte = base + rem as u8;`
            *   **Note**: Since `rem < 26`, `base + rem` fits in `u8` (max 'Z'). No overflow check needed for the addition itself given the modulo constraint.
    *   **Return**: `Some(byte)`.

2.  **Implement `main`**:
    *   Check `std::env::args().count() != 3`. If true, print `"invalid\n"` and exit with code 0.
    *   Get `arg_value_str` = args[1].
    *   Get `arg_mode_str` = args[2].
    *   **Parse Value**:
        *   Try `i32::from_str_radix(arg_value_str, 10)`.
        *   If error (invalid format, empty string), return `"invalid"`.
        *   Let `parsed_value = result`.
    *   **Parse Mode**:
        *   Try `u8::from_str_radix(arg_mode_str, 10)`.
        *   If error, return `"invalid"`.
        *   Check if `parsed_mode > 1`. If true, return `"invalid"`. (Note: `from_str_radix` allows values up to 255 for u8, so we must enforce the contract limit of max 1).
    *   **Call Helper**:
        *   `let result = fmt_promoted_byte(parsed_value, parsed_mode);`
    *   **Handle Result**:
        *   If `result.is_none()`, print `"invalid\n"`.
        *   If `Some(byte)`:
            *   Convert to char: `let ch = byte as u8 as u32; let c = char::from_u32(ch).unwrap();` (unwrap is safe because byte is ASCII range). Or simply `char::from(byte)` requires `byte` to be valid UTF-8 single byte, which it is for ASCII. Note: `char::from` takes a `u32`. Cast `byte as u32`.
            *   Print `c` followed by `\n`.
    *   Exit with code 0.

**Branch Order & State:**
1.  Arg count check.
2.  Value parsing (strict radix 10).
3.  Mode parsing (strict radix 10).
4.  Mode range check (>1 is invalid per contract "modes other than 0 or 1").
5.  Helper call.
6.  Output formatting.

## Rust ownership and safety decisions

*   **Pointers/Arrays**: No raw pointers used. `std::env::args()` returns an iterator over owned `String`s. Access via `.nth(1)` and `.nth(2)` or collecting to a vector is preferred for simplicity, or iterator indexing if available. Since we need exactly 3 args (main + 2), checking length first is safe.
*   **Allocations**: Strings allocated by `env::args`. Dropped at end of scope.
*   **Numeric Types**:
    *   Input strings parsed to `i32` and `u8`.
    *   Intermediate calculations use `u32` for absolute value and modulo to ensure unsigned arithmetic safety, then cast down to `u8` for byte result.
    *   `i32::unsigned_abs()` is safe for all `i32` except `i32::MIN` (which is -2147483648). However, our pre-check limits value to `-99..=99`, so `unsigned_abs()` is perfectly safe and won't panic.
*   **Bounds Checks**:
    *   Explicit checks for `-99..=99` and `0..=1` are mandatory before calling logic or as part of the helper's contract.
    *   Modulo `% 26` is safe because dividend is non-negative (`unsigned_abs`).
*   **Char Conversion**:
    *   `char::from_u32(byte as u32)` is the standard way. Since `byte` is derived from `'A'..='Z'`, it's always valid Unicode scalar value.

## Boundary cases and verification

**Representative Inputs:**

| Input (VALUE MODE) | Expected Output | Branch/Invariant Tested |
| :--- | :--- | :--- |
| `0 0` | `A\n` | Zero value, mode 0 |
| `1 0` | `B\n` | Positive value, mode 0 |
| `-1 0` | `B\n` | Negative value, abs logic |
| `25 0` | `Z\n` | Max mod result 'A'+25 |
| `26 0` | `A\n` | Modulo wrap-around ('A'+26%26) |
| `-99 1` | `a\n` (Wait, 'A'+99%26='A'+21='V') -> `V\n` | Mode 1 repair behavior, max negative |
| `99 1` | `V\n` | Mode 1 repair behavior, max positive |
| `100 0` | `invalid\n` | Value out of range (bound check) |
| `-100 0` | `invalid\n` | Value out of range (bound check) |
| `0 2` | `invalid\n` | Mode out of range (bound check in main or helper) |
| `abc 0` | `invalid\n` | Non-integer input |
| `1 0x1` | `invalid\n` | Invalid format for mode (hex vs dec) |
| `1 0` (extra arg) | `invalid\n` | Wrong arg count |
| `1` (missing arg) | `invalid\n` | Wrong arg count |

**Verification Properties:**
1.  **Helper Purity**: `fmt_promoted_byte(-99, 0)` and `fmt_promoted_byte(99, 0)` must yield identical results (`V`). Helper handles symmetry via `unsigned_abs`.
2.  **Mode Equivalence**: For any valid `value`, `fmt_promoted_byte(value, 0)` == `fmt_promoted_byte(value, 1)`. This verifies the repair of C's UB.
3.  **Range Enforcement**: The harness must verify that inputs outside `-99..=99` or modes other than `0, 1` result in `None` (in helper) or `"invalid\n"` (in main).
4.  **ASCII Invariant**: The output character is always in range `'A'..='Z'`.

**Empty/Truncated Input:**
*   Empty string for value/mode fails `from_str_radix`.
*   Trailing whitespace in args (e.g., `"1 "`) fails strict parsing (`end != text` equivalent in Rust's `from_str_radix`? Actually, `i32::from_str` does NOT allow trailing whitespace. It parses strictly until the last digit if valid, but standard parser behavior for strings with trailing non-digits usually fails or parses prefix?
    *   *Correction*: `i32::from_str_radix("10a", 10)` returns `Err`. `i32::from_str("10a")` also returns `Err`. The C code explicitly checks `*end != '\0'`. Rust's standard library `FromStr` trait generally consumes the *entire* string for integer parsing if successful? No, `std::num::ParseIntError` covers invalid digits. However, does `10 20` fail? `i32::from_str("10 20")` fails because of the space.
    *   Wait, the contract says "no whitespace". The C code checks `*end != '\0'`. In Rust, `i32::from_str_radix(str, 10)` will fail if there is trailing garbage? Let's check docs. `FromStr` for integers does *not* guarantee it consumes the whole string in older versions, but usually `parse::<T>()` on a string with trailing content fails if the parser doesn't stop? Actually, `str.parse()` generally requires the string to be exactly the number or fail if there's non-parseable suffix.
    *   To be strictly compliant with C's "no trailing chars", using `i32::from_str_radix` is sufficient because it returns an error for any suffix that isn't part of the radix representation (like letters). But what about `"1 2"`? `from_str("1 2")` fails.
    *   What about `"+1"`? Rust allows leading `+`. C code allows `+` and `-` or digit. `parse` handles this.
    *   Key difference: C rejects `"1."` (dot is not digit). Rust `i32::from_str("1.")` also rejects it.
    *   So standard parsing is sufficient for "strict base-10 integer".

**Overflow:**
*   The helper pre-checks `-99..=99`. No `i32` overflow occurs in the logic path because values are small.
*   `unsigned_abs()` on small positive/negative ints is safe.
