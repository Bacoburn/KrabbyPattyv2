## Rust interface

The crate root must expose:

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    MissingField,
}

pub fn err_short_parse(value: i32, mode: u8) -> Result<i32, Error>
```

`main` (or the program entry point) must call `err_short_parse` after validating CLI input. The helper is pure and stateless; all I/O resides in `main`.

## Observable behavior

**Input consumption:**
- The program expects exactly two command-line arguments (`argc == 3`).
- Argument 1: `VALUE`, a base-10 signed integer with optional leading `+` or `-`, no whitespace, fully consumed (no trailing characters). Range: `-99..=99`.
- Argument 2: `MODE`, a base-10 unsigned integer with optional leading `+` or `-`, no whitespace, fully consumed. Range: `0..=1`.
- If `argc != 3`, any argument fails syntax/range checks, or contains invalid characters/trailing data, print `invalid\n` to stdout and exit 0.

**Output:**
- On valid input where `mode == 0`: print `Ok(2 * value + 1)` as a decimal integer followed by `\n`. Exit 0.
- On valid input where `mode == 1`: print `missing field\n`. Exit 0. (This simulates the "short parse" bug where only one field was available in the C source's simulated buffer).
- On invalid input: print `invalid\n`. Exit 0.

**Stderr:** Empty always.

**Exit status:** Always 0.

## Step-by-step implementation

1. **Entry Point (`main`)**
   - Check `env::args().count() == 3`. If not, print "invalid" and exit 0.
   - Extract `argv[1]` and `argv[2]`.

2. **Parse VALUE**
   - Use a helper or manual logic to parse `value_str`:
     - Check if the string is empty. If so, return invalid.
     - Determine sign: if starts with `+`, consume it; if `-`, set sign negative and consume. Else sign positive.
     - Iterate remaining chars. All must be `'0'..='9'`. If not, return invalid.
     - Compute numeric value using `saturating_mul` and `saturating_add` to avoid overflow during parsing, or use `i32::from_str_radix` on the substring if it doesn't start with sign, handling sign separately. A safer approach: try `i32::from_str_radix(value_str, 10)`. If it succeeds, verify no trailing content was ignored (though `from_str_radix` consumes all, so this is safe). However, the C code checks for trailing `\0` via `end == text` logic which implies strict consumption. `i32::from_str_radix` returns an error if there's any non-digit char, but doesn't check leading/trailing whitespace explicitly in the same way. The C code requires no whitespace and full consumption.
     - Let's use `i32::from_str_radix(value_str, 10)`. If it returns `Err`, print "invalid" and exit 0.
     - Check if `value` is within `-99..=99`. If not, print "invalid" and exit 0.

3. **Parse MODE**
   - Try `u8::from_str_radix(mode_str, 10)`. Note: `u8::from_str_radix` expects unsigned input. The C code allows leading `+` or `-`. If the string starts with `-`, it's invalid for unsigned mode in C context (since `parse_arg` checks `*text != '+' && *text != '-' && ...` but then uses `strtol` which parses signed, but casts to `int` and compares against `minimum=0`). Wait, the C code uses `long value = strtol(...)`. If the user passes `-1`, `value` is -1. Then `value < minimum (0)` triggers return 0. So negative mode is invalid.
   - Therefore, parse as `i32` first, then check if it fits in `u8` and is non-negative. Or just use `i32::from_str_radix` and check range `0..=1`.
   - If parsing fails, print "invalid" and exit 0.
   - Check if mode (`as i32`) is within `0..=1`. If not, print "invalid" and exit 0.

4. **Call Helper**
   - Call `err_short_parse(value, mode as u8)`.

5. **Handle Result**
   - If `Ok(result)`: print `{result}\n` to stdout.
   - If `Err(Error::MissingField)`: print "missing field\n" to stdout.
   - If `Err(Error::InvalidInput)`: This branch should theoretically not be reached from `main` because `main` validates the inputs before calling. However, if it were, print "invalid\n". In this specific design, `main` guarantees valid input types and ranges for the helper, so only `MissingField` or `Ok` are possible outcomes from the helper given `main`'s guards.

6. **Exit**
   - Exit with status 0.

## Rust ownership and safety decisions

- **Parsing**: Use `i32::from_str_radix` for robust, safe parsing. It handles sign and full consumption. If you want to replicate the C logic exactly (e.g., allowing `+` prefix explicitly), manual parsing is possible but `from_str_radix` is standard and safe. The C code accepts `+` and `-` as valid starting characters. `i32::from_str_radix` also accepts these.
- **Range Checks**: Perform explicit `value < -99 || value > 99` and `mode != 0 && mode != 1` checks in `main`. This ensures the helper receives pre-validated data, isolating its logic to the "repaired" behavior described in the contract (which assumes valid inputs or handles invalid ones via specific errors).
- **Helper Precondition**: The contract states Kani calls the helper directly across full domains. Inside `err_short_parse`, you MUST check `value` and `mode` ranges yourself, as `main`'s guards won't be present in verifier builds.
  - Check: `if value < -99 || value > 99 || mode > 1 { return Err(Error::InvalidInput); }`
- **Arithmetic**: `2 * value + 1`. Since `value` is guaranteed `-99..=99`, `2*value` is `-198..=198`, plus 1 is `-197..=199`. This fits comfortably in `i32` and even `i16`. No overflow checks needed inside the helper for valid inputs.
- **Memory**: No heap allocations, pointers, or manual memory management required. Use stack primitives (`i32`, `u8`, `&str`).

## Boundary cases and verification

- **Value -99, Mode 0**: `2 * (-99) + 1 = -197`. Output: `-197\n`.
- **Value 99, Mode 0**: `2 * 99 + 1 = 199`. Output: `199\n`.
- **Value 0, Mode 0**: `2 * 0 + 1 = 1`. Output: `1\n`.
- **Any Value, Mode 1**: Output: `missing field\n`.
- **Missing Argument (`argc != 3`)**: Output: `invalid\n`.
- **Extra Argument**: Output: `invalid\n`.
- **Invalid Character in VALUE** (e.g., "abc"): Output: `invalid\n`.
- **Trailing Whitespace in VALUE** (e.g., "10 "): `i32::from_str_radix` will fail, output: `invalid\n`. Matches C behavior (`*end != '\0'`).
- **Value 100**: Output: `invalid\n`.
- **Value -100**: Output: `invalid\n`.
- **Mode 2**: Output: `invalid\n`.
- **Mode -1** (parsed as i32 then checked): Output: `invalid\n`.

**Invariant to verify**: For any input that passes CLI validation (`mode` is 0 or 1, `value` is in range), the output is deterministic and depends solely on `mode`:
- Mode 0: Pure arithmetic result.
- Mode 1: Constant string "missing field".
