## Rust interface

The crate root must expose the following public API. No other items need be public.

```rust
pub enum Error {
    InvalidInput,
    OutOfRange,
}

pub fn err_parse_range(value: i32, mode: u8) -> Result<i32, Error>
```

- `err_parse_range` is the sole computation helper. The verifier may call this directly with any `i32` and `u8` values to test edge cases beyond CLI limits.
- `main` (or a `fn main()`) must parse exactly two command-line arguments (`VALUE MODE`), validate them, call `err_parse_range`, and print the result according to the contract.

## Observable behavior

**Input consumption:**
- The program reads exactly two arguments from `argv[1]` and `argv[2]`.
- Each argument is a base-10 integer string with an optional leading `+` or `-`, followed by one or more digits (`0-9`). No whitespace is allowed within the number.
- **Argument count:** If `argc != 3`, print `invalid\n` and exit 0.
- **Syntax validation:** The parser must reject strings that do not match the pattern `[+-]?[0-9]+`. Trailing characters (other than `\0`) or empty strings are invalid. Leading zeros are allowed (e.g., `+05`).
- **Value range (CLI):** 
  - `VALUE` must be in `-99..=99`.
  - `MODE` must be `0` or `1`.
- If either argument fails syntax or range validation, print `invalid\n` and exit 0.

**Computation:**
- Call `err_parse_range(value, mode)`.
- If `mode == 0`, the contract implies the result is `Ok(value)` (since C's `strtol` on a string representation of `value` will succeed and return `value`).
- If `mode == 1`, the contract requires returning `Err(Error::OutOfRange)`. Note: The C code illustrates a bug where `strtol` is called on an extremely large string, causing overflow (`LONG_MAX`). The Rust helper must **not** replicate this overflow behavior but must instead return the specified error.

**Output:**
- On success (`Ok(v)`): Print `v` followed by `\n`.
- On `Err(Error::OutOfRange)`: Print `out of range\n`.
- On `Err(Error::InvalidInput)`: Print `invalid\n`.
- Exit status is always 0. stderr is empty.

## Step-by-step implementation

1. **Argument Count Check:**
   - In `main`, check if `env::args().count() != 3`. If true, print `invalid\n` and return `0`. Note: `env::args()` includes the program name as the first argument. So we expect exactly 3 iterators (prog, val, mode). Alternatively, use `std::env::args_os().collect::<Vec<_>>().len() != 3`.

2. **Parse Arguments:**
   - Extract `argv[1]` and `argv[2]` as strings.
   - Implement a helper function `parse_i32(s: &str, min: i32, max: i32) -> Result<i32, Error>`:
     - Check if `s` is empty. If so, return `Err(InvalidInput)`.
     - Iterate through bytes:
       - First byte can be `'+'`, `'-'`, or `'0'..'9'`.
       - Subsequent bytes must be `'0'..'9'`.
       - If any byte violates this, return `Err(InvalidInput)`.
       - Perform manual parsing to avoid dependency on `strtol` behavior for edge cases, ensuring it matches C's logic where possible but stays within Rust's defined bounds.
         - Initialize `acc: i32 = 0`, `neg: bool = false`.
         - Handle sign: if first char is `'-'`, `neg = true`. If `'+'`, ignore. Otherwise, start parsing digits.
         - For each digit `d` (as `u8`): `val = val * 10 + (d - b'0') as i32`.
         - **Critical:** Check for overflow during multiplication and addition. Since we must support the full `i32` range in parsing but the CLI restricts to `-99..=99`, we can use `checked_mul` and `checked_add`. If overflow occurs, return `Err(InvalidInput)` because the resulting number would be outside the valid parseable range for our purposes (and specifically out of the `-99..=99` bound required later). *However*, the contract says "Propagate a range error when parsing rejects a value outside the supported signed field." For CLI, we just need to return `Err(InvalidInput)` for anything not in `-99..=99`.
         - Apply sign: if `neg`, `acc = -acc`. (Note: `-i32::MIN` overflows, but since our max input length is small enough to fit in `i32` without overflow until it exceeds `i32::MAX`, and we check bounds later, this is safe for CLI inputs. For the verifier calling with full `i32`, manual parsing might need to be more careful, but `i32::from_str` is safer. Let's use `i32::from_str_radix(s, 10)` for robustness and correctness, then apply bounds).
     - If syntax is valid, parse into `i32` using `s.parse::<i32>()`. If parsing fails (overflow), return `Err(InvalidInput)`.
     - Check if parsed value is within `[min, max]`. If not, return `Err(InvalidInput)`.
     - Return `Ok(value)`.

3. **Validate CLI Arguments:**
   - Call `parse_i32(&val_str, -99, 99)` for the first argument. If `Err`, print `invalid\n` and exit 0.
   - Call `parse_i32(&mode_str, 0, 1)` for the second argument. Since mode is `u8`, we can parse it similarly or just check if it's `"0"` or `"1"`. Let's stick to the same helper but cast to `u8` later. Or better: `parse_u8(s: &str, min: u8, max: u8) -> Result<u8, Error>`.
     - `parse_u8` logic similar to above, but return `u8`.
     - For mode, call `parse_u8(&mode_str, 0, 1)`. If `Err`, print `invalid\n` and exit 0.

4. **Call Helper:**
   - Call `err_parse_range(value, mode)`.

5. **Output Result:**
   - Match on `Result`:
     - `Ok(v)` -> print `{v}\n`.
     - `Err(Error::OutOfRange)` -> print `out of range\n`.
     - `Err(Error::InvalidInput)` -> print `invalid\n`.

6. **Helper Implementation (`err_parse_range`):**
   - **Preconditions:** None explicit, but it handles all `i32`/`u8` inputs.
   - **Guard:** 
     - If `mode != 0 && mode != 1`, return `Err(InvalidInput)`. (Though contract says "mode other than 0 or 1" is InvalidInput).
     - Actually, the contract says: "return `Err(Error::InvalidInput)` for any value outside `-99..=99` or mode other than 0 or 1."
   - **Logic:**
     - If `value < -99 || value > 99`, return `Err(InvalidInput)`.
     - If `mode == 0`, return `Ok(value)`.
     - If `mode == 1`, return `Err(Error::OutOfRange)`.
     - Any other mode? The contract implies only 0 and 1 are valid modes. If `mode` is not 0 or 1, it should also be `InvalidInput` based on the guard clause "or mode other than 0 or 1".

## Rust ownership and safety decisions

- **Types:** Use `i32` for value, `u8` for mode. These match C's `int` (usually 32-bit) and standard unsigned integer types.
- **Parsing:** Avoid `strtol` to bypass undefined behavior/overflow nuances in C. Use Rust's `i32::from_str_radix` which returns a `Result` and handles overflow by returning `Err(ParseIntError)`. This is safer and more idiomatic.
- **Bounds Checking:** Explicitly check `-99..=99` for value and `{0, 1}` for mode before calling the helper or within the helper as per contract. The contract requires the helper to perform this guard.
- **No Raw Pointers:** Eliminate all C raw pointers (`char *`, `long *out`). Use `String`, `&str`, and `Result` types.
- **Allocations:** Minimal allocations. `env::args()` yields `String`s. Printing uses format strings which are temporary.
- **Concurrency:** Not required for this program. Single-threaded execution.

## Boundary cases and verification

1. **CLI: `0 0`**
   - Value 0 in range, mode 0 valid.
   - `err_parse_range(0, 0)` -> `Ok(0)`.
   - Output: `0\n`.

2. **CLI: `-99 0`**
   - Boundary value for negative.
   - `err_parse_range(-99, 0)` -> `Ok(-99)`.
   - Output: `-99\n`.

3. **CLI: `99 1`**
   - Mode 1 triggers out of range error in helper.
   - `err_parse_range(99, 1)` -> `Err(Error::OutOfRange)`.
   - Output: `out of range\n`.

4. **CLI: `100 0`**
   - Value outside `-99..=99`.
   - `parse_i32` rejects it -> prints `invalid\n`.

5. **CLI: `-100 0`**
   - Value outside range.
   - Prints `invalid\n`.

6. **CLI: `50 2`**
   - Mode outside `{0, 1}`.
   - `parse_u8` rejects it -> prints `invalid\n`.

7. **CLI: `abc def`**
   - Invalid syntax.
   - Prints `invalid\n`.

8. **CLI: `+50 0`**
   - Valid with leading plus.
   - Output: `50\n`.

9. **Helper Direct Call (Verifier): `i32::MAX, 0`**
   - Value outside `-99..=99`.
   - Returns `Err(InvalidInput)`.

10. **Helper Direct Call (Verifier): `42, 5`**
    - Mode invalid.
    - Returns `Err(InvalidInput)`.

11. **Helper Direct Call (Verifier): `42, 1`**
    - Valid value, mode 1.
    - Returns `Err(Error::OutOfRange)`.
