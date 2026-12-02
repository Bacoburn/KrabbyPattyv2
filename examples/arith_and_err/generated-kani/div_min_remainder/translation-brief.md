## Rust interface

```rust
pub fn div_min_remainder(value: i32, mode: u8) -> Option<i32>
```

**Call Sites:**
- **`main` (in `src/main.rs`)**: Must call `div_min_remainder` with parsed arguments to determine the output string.
- **Kani/Verifier**: Calls `div_min_remainder` directly across full `i32` and `u8` domains for formal verification.

**Responsibility Split:**
- **`main`**: Argument parsing, validation of range (`-99..=99`) and mode (`0` or `1`), I/O (stdin/stdout), and exit status management.
- **`div_min_remainder`**: Core logic. Input validation (contract requires returning `None` for invalid ranges/modes inside the helper per Kani contract instructions), computation using `checked_rem`, and handling undefined behavior repair (Mode 1).

## Observable behavior

**Input:**
- Exactly two command-line arguments: `VALUE MODE`.
- **Syntax**: Base-10 integers, optional leading sign (`+` or `-`), no whitespace.
- **Validation Scope (`main`)**:
    - `VALUE`: Must be in range `-99..=99`.
    - `MODE`: Must be `0` or `1`.
- **EOF/Termination**: Program exits immediately after processing the two arguments. No loop over stdin.

**Output (stdout):**
- If args are malformed/out-of-range: `invalid\n`
- If args are valid but helper returns `None`: `division error\n`
- If helper returns `Some(n)`: `{n}\n`

**Exit Status:**
- Always `0`, regardless of validity or computation result.

**Error Handling (stderr):**
- Empty stderr. All errors are communicated via stdout and exit code 0.

## Step-by-step implementation

1.  **Main Function Setup**:
    - Import `std::env;`.
    - Get arguments via `env::args().collect::<Vec<String>>();`.
    - Check length: If `argv.len() != 3`, print `"invalid\n"` and exit with status 0.

2.  **Parsing Helper (`parse_arg` logic in main)**:
    - Create a local helper function or inline logic to parse a string `&str` into `i32` with bounds checks.
    - **Constraints**:
        - First char must be `+`, `-`, or digit `0-9`. If not, return failure.
        - Parse using `s.parse::<i64>()` (or `i32::from_str`) to capture potential overflow before range check. *Note: Contract says "base-10 integer... no whitespace". C uses `strtol`. Rust `i32::from_str` returns error on out-of-range. We must treat out-of-range parse as invalid input for the CLI context, consistent with C's `value < minimum || value > maximum` check after parsing.*
        - Check if parsed `i64` is within `[minimum, maximum]`.
            - For VALUE: min `-99`, max `99`.
            - For MODE: min `0`, max `1`.
        - If any check fails, return failure.
    - **Order**: Syntax check -> Parse -> Range Check.

3.  **Parsing Arguments in Main**:
    - Call parse logic on `argv[1]` with `min=-99`, `max=99`. Let result be `value: i32`. If fail, print `"invalid\n"`, exit 0.
    - Call parse logic on `argv[2]` with `min=0`, `max=1`. Let result be `mode: u8`. If fail, print `"invalid\n"`, exit 0.

4.  **Call Helper**:
    - Compute `result = div_min_remainder(value, mode)`.

5.  **Output Logic**:
    - Match on `result`:
        - `Some(n)` -> Print `{n}\n`
        - `None` -> Print `"division error\n"`

6.  **Exit**:
    - Return `0` (or `process::exit(0)`).

7.  **Helper Implementation (`div_min_remainder`)**:
    - **Input Validation**:
        - Check if `value < -99 || value > 99`. If true, return `None`.
        - Check if `mode != 0 && mode != 1`. If true, return `None`.
    - **Logic**:
        - If `mode == 1`: Return `None` explicitly (repairing undefined behavior).
        - If `mode == 0`:
            - Perform `value.checked_rem(-3)`.
            - Return `Some(rem)` if successful. *Note: In Rust, `i32::MIN % -1` is well-defined and returns 0, but the contract explicitly requires using `checked_rem` to reject pairs with unrepresentable quotients. However, `value` is constrained to `-99..=99`, so `checked_rem(-3)` will never fail for valid mode 0 inputs. The "unrepresentable quotient" guard in the C code was specifically for `INT32_MIN % -1`. Since our input range is small, we just implement the logic as specified.*
            - Return `Some(value.rem_euclid(3) * i32::from(value.signum()))`? No, simple `%` is fine because remainder fits in `i32` for this range. Use `value % -3` directly since it's safe within bounds, or use `checked_rem` to strictly follow "Use `checked_rem`" instruction.
            - Implementation: `value.checked_rem(-3).map(Some)?`? No.
            - Correct Logic:
              ```rust
              if mode == 0 {
                  return value.checked_rem(-3);
              } else {
                  None
              }
              ```

## Rust ownership and safety decisions

**Pointers/Allocations**:
- C uses `char*` and `long` for parsing. Rust uses `String` (from CLI args) and `i32`/`i64`. No manual memory management required.
- No shared state or concurrency.

**Ownership/Lifetime**:
- Arguments are moved from `env::args()` into local variables.
- Strings passed to helper logic if refactored should use `&str`.

**Types and Traits**:
- Use `i32` for values.
- Use `u8` for mode.
- Use `std::str::FromStr` or `.parse::<T>()` for parsing.
- Import `std::env`, `std::process`, `std::num::ParseIntError`.

**Bounds and Conversions**:
- Parsing: Parse to `i64` first to detect overflow relative to `i32::MIN/MAX` if necessary, but since CLI limits are `-99..=99`, parsing directly to `i32` is safe *if* we handle the error case. However, `strtol` in C accepts wider ranges. The contract says "Validate ... value range ... in main".
- If I parse `argv[1]` as `i32::from_str`, and the input is `2147483648` (outside i32), it returns an error. This matches C's behavior where `strtol` parses, then range check fails? No, C checks `value < min || value > max`. If `strtol` overflows `long`, it sets `ERANGE`. The C code does *not* check `ERANGE` from `strtol` explicitly in the snippet provided, but `strol` returns `LONG_MIN/MAX` on overflow. Since our min/max are small (-99/99), a parse error (overflow) means the value is definitely outside range.
- Safest approach: Parse as `i64`. Check if it fits in `[-99, 99]`. If it doesn't fit in `i64` bounds (impossible for standard int parsing of short strings unless huge), or if it's out of specific small bounds, reject.

**Defined Repair**:
- Mode 1 always returns `None`. This is a safe, defined behavior replacing C's UB.

## Boundary cases and verification

**Representative Inputs**:
1.  `"0 0"` -> `div_min_remainder(0, 0)` -> `Some(0)`. Output: `0\n`.
2.  `"10 0"` -> `div_min_remainder(10, 0)` -> `Some(1 % -3 = 1)`? No `10 % -3` is `1`. Output: `1\n`.
3.  `"-10 0"` -> `-10 % -3` is `-1`. Output: `-1\n`.
4.  `"99 0"` -> `99 % -3 = 0`. Output: `0\n`.
5.  `"-99 0"` -> `-99 % -3 = 0`. Output: `0\n`.
6.  `"100 0"` -> Value out of range (`>99`). CLI prints `invalid\n`.
7.  `"98 1"` -> Mode 1. Helper returns `None`. Output: `division error\n`.
8.  `"50 2"` -> Mode out of range. CLI prints `invalid\n`.
9.  `"abc 0"` -> Parse failure. CLI prints `invalid\n`.
10. `"-99 -1"` -> Parse failure for mode (negative). CLI prints `invalid\n`.

**Verification Properties**:
- **Helper Bounds**: The helper *must* return `None` if called externally with `value < -99` or `value > 99`.
- **Helper Mode**: The helper *must* return `None` if called externally with `mode != 0 && mode != 1`.
- **Mode 1 Repair**: Regardless of value, `mode == 1` implies `None`.
- **Exit Code**: Always 0.

**Tricky Logic**:
- `checked_rem` is safe for all `i32` inputs except possibly when divisor is `-1` and numerator is `INT32_MIN` (which returns `INT32_MIN`, which *is* representable, but quotient `INT32_MAX + 1` is not). Wait: `i32::MIN % -1` in Rust is `0`. The quotient is `i32::MIN / -1 = i32::MIN.wrapping_neg()`? No. `-2147483648 / -1 = 2147483648`. This overflows `i32`.
- However, our input range is `-99..=99`. `99` divided by `-1` or `-3` never overflows.
- The instruction "Use `checked_rem` to reject the pair with an unrepresentable quotient" applies to the general contract logic if it were called with wider ranges. Since we clamp inputs in main, and helper validates range, we are safe. If the verifier calls with `INT32_MIN` and mode 0 (div -3), `checked_rem` succeeds. If verifier calls with `INT32_MIN` and a mode that implies div -1? Mode only allows -3 or -1.
    - If `mode=1`, we return `None` before computing.
    - If `mode=0`, divisor is `-3`. `INT32_MIN % -3` does not have an unrepresentable quotient (quotient is `715827883`, fits in i32).
    - So `checked_rem` will always succeed for valid inputs in this specific contract scope, but we must use it.

**Code Snippet for Helper**:

```rust
pub fn div_min_remainder(value: i32, mode: u8) -> Option<i32> {
    // Contract validation
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    match mode {
        0 => {
            // Mode 0: divide by -3
            value.checked_rem(-3)
        }
        1 => {
            // Mode 1: Repair UB (INT32_MIN % -1)
            // Always returns None per contract
            None
        }
        _ => None, // Should be covered above, but for exhaustiveness
    }
}
```
