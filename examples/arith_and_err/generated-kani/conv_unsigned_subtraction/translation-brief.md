## Rust interface

```rust
pub fn conv_unsigned_subtraction(value: i32, mode: u8) -> Option<i64>
```

**Callers:**
- `main`: Parses CLI args, calls this helper, prints result.
- Kani/Verifier: Calls this helper directly with arbitrary `i32` and `u8`.

**Responsibilities within `conv_unsigned_subtraction`:**
1.  **Guarding:** Return `None` if `value` is outside `-99..=99` or `mode` is not `0` or `1`. This check must happen *before* any arithmetic involving the inputs to ensure defined behavior for invalid states.
2.  **Mode 0 Logic:** Convert `value` to its absolute value (widened to `i64`), add 5, subtract 5? No, the C code does:
    -   `available = abs(value) + 5`
    -   `cost = 5`
    -   result is `available - cost`.
    Wait, the contract says: "Mode 0 returns `Some(i64::from(value.abs()))`". Let's trace C.
    C Mode 0: `available = abs(value) + 5`, `cost = 5`. `result = available - cost = abs(value)`.
    So yes, Mode 0 returns the absolute value of the original signed input, as a positive number (conceptually), but in Rust we return `i64`. The contract explicitly says return `Some(i64::from(value.abs()))`.
3.  **Mode 1 Logic:** Contract says: "Mode 1 returns `Some(-5)`".
    C Mode 1: `available = abs(value) + 0`, `cost = available + 5`. `result = available - cost = -5`.
    In C, this is `uint32_t` subtraction wrapping. The result is `-5` as an unsigned integer? No, `printf %PRIu32` prints the unsigned interpretation. However, the contract *defines* the repaired behavior for Mode 1 as returning `Some(-5)` (a signed i64). We must follow the contract's repaired result, not the C undefined/wrapping behavior, because the prompt states: "If the contract defines a repaired result for a path where C has undefined behavior, use that result." Although this specific path isn't technically undefined in Rust (if we cast to i64 first), the contract explicitly mandates `Some(-5)`.

## Observable behavior

**Input Consumption:**
-   Reads exactly two command-line arguments: `VALUE` and `MODE`.
-   **Argument Syntax:**
    -   Base-10 integer.
    -   Optional leading `+` or `-`.
    -   No whitespace inside the number.
    -   Must consume the entire string (no trailing characters).
-   **Range Constraints (Checked in `main`):**
    -   `VALUE`: Integer between `-99` and `99` inclusive.
    -   `MODE`: Integer between `0` and `1` inclusive.

**Output & Exit Status:**
-   **Success Case:** Valid pair of arguments.
    -   Prints the result of `conv_unsigned_subtraction(value, mode)` followed by a newline `\n`.
    -   Since valid args always return `Some(...)`, it prints the integer representation.
    -   Exit status: `0`.
    -   Stderr: Empty.
-   **Invalid CLI Case:**
    -   Wrong number of arguments (`argc != 3`).
    -   Malformed syntax (e.g., non-digit chars, no digits, leading garbage).
    -   Out-of-range values (`value < -99`, `value > 99`, `mode < 0`, `mode > 1`).
    -   Action: Print `"invalid\n"` to stdout.
    -   Exit status: `0`.
-   **Invalid Conversion Case:**
    -   Valid CLI syntax and ranges (so arguments are parsed successfully).
    -   However, if we were in a verifier context where the helper returns `None` despite valid parsing? The contract says for the CLI, we check validity in `main`. The prompt says: "For a valid argument pair whose helper returns `None`, print `invalid conversion` and a newline."
    -   Wait, the contract states: "Return `None` for any value outside `-99..=99` or mode other than 0 or 1." And "Validate the argument count, syntax, value range and supported mode in `main`."
    -   This implies that if the CLI validation passes, the values *must* be in `-99..=99` and mode `0/1`. Therefore, the helper will *always* return `Some(...)` for valid CLI inputs.
    -   However, the contract explicitly lists a case: "For a valid argument pair whose helper returns `None`, print `invalid conversion`". This suggests we should check the Option return value. If it's `Some(n)`, print `n`. If `None`, print `invalid conversion`.

**Edge Cases in Parsing:**
-   `+10`, `-5`, `0`, `1`.
-   Leading zeros: `007` is valid integer 7? `strtol` handles this. Rust's `parse::<i32>()` also handles this.
-   Overflow: `strtol` in C checks `LONG_MIN/MAX`. In Rust, parsing into `i32` will return an error on overflow, which we treat as syntax invalidity (or just let `parse` fail).

## Step-by-step implementation

1.  **Implement `main`:**
    -   Check `env::args()` count. Must be exactly 3 (program name + 2 args). If not, print `"invalid\n"` and exit(0).
    -   Get `argv[1]` and `argv[2]`.
    -   Parse `argv[1]` as `i32`.
        -   Use `<str>::parse::<i32>()`.
        -   If parse fails (invalid syntax, overflow), print `"invalid\n"` and exit(0).
    -   Parse `argv[2]` as `u8`? Or `i32` then cast? The contract says mode is `u8` in the signature, but CLI parsing usually yields integers. Let's parse as `i32` first to check range easily, or `u8`.
        -   Parse `argv[2]` as `i32` (or `u32`). Let's use `i32` for consistency with general integer parsing, then restrict.
        -   Actually, contract says `mode: u8`. Let's parse as `u8`? No, `u8::from_str` might not handle `+1` well or might be strict. Better to parse as `i32` and validate range `0..=1`.
    -   Validate `value` in `-99..=99`. If out of bounds, print `"invalid\n"` and exit(0).
    -   Validate `mode` (parsed from string) in `0..=1`. If out of bounds, print `"invalid\n"` and exit(0).
    -   Call `conv_unsigned_subtraction(value, mode_as_u8)`.
    -   Handle the `Option<i64>` result:
        -   If `Some(n)`, print `"{n}\n"`.
        -   If `None`, print `"invalid conversion\n"`.

2.  **Implement `conv_unsigned_subtraction`:**
    -   **Input:** `value: i32`, `mode: u8`.
    -   **Guard Checks:**
        -   If `value < -99 || value > 99`, return `None`.
        -   If `mode != 0 && mode != 1`, return `None`.
    -   **Compute:**
        -   Use a `match` on `mode`.
        -   **Case `0`:**
            -   Calculate `abs_value = value.unsigned_abs() as i64`. Note: `i32::unsigned_abs()` exists in Rust 1.51+. Or `value.abs() as u64 as i64`? No, just cast to `i64` after abs.
            -   Contract says: `Some(i64::from(value.abs()))`.
            -   Wait, `value.abs()` returns `u32` (if overflow) or panic? `i32::abs` returns `u32` in older Rust or panics on `MIN`. Here range is `-99..=99`, so `abs()` is safe.
            -   Result: `Some(value.abs() as i64)`.
        -   **Case `1`:**
            -   Contract says: `Some(-5)`.
            -   Result: `Some(-5)`.

    *Correction on Mode 0 Logic vs C:*
    The contract explicitly simplifies Mode 0 to `value.abs()`. I must follow the contract, not re-implement the C logic step-by-step if the contract provides a simplified equivalent. The prompt says "Use the contract for the required interface... Use the C source for the algorithm...". But it also says "If the contract defines a repaired result... use that result."
    For Mode 0, `abs(value)` is the result. In C: `available = abs + 5`, `cost = 5`, `res = available - cost = abs`. So they match.
    For Mode 1, Contract says `Some(-5)`. C calculates `unsigned` wrap around to a large number if interpreted as unsigned, or `-5` in two's complement representation of the bits. Since we are returning `i64`, and the contract *defines* it as `-5`, we return `-5`.

3.  **Rust APIs:**
    -   `std::env::args`
    -   `<str>::parse`
    -   `Option::map_or_else` or `match` for printing.
    -   `i32::abs`

## Rust ownership and safety decisions

1.  **String Parsing:**
    -   CLI args are `&str`. Use `std::str::FromStr`.
    -   `parse::<i32>()` is safe. It returns `Result<i32, ParseIntError>`. On error, treat as invalid CLI input.
2.  **Integer Conversion:**
    -   `value.abs()` returns `u32` for `i32` inputs that are not `MIN`. Since we guard `-99..=99`, it's safe.
    -   Cast `u32` to `i64` via `as i64`.
3.  **Mode Handling:**
    -   Input `mode` is `u8`. Guard checks `mode == 0 || mode == 1`.
4.  **Return Types:**
    -   Helper returns `Option<i64>`.
    -   CLI prints `i64` directly.

## Boundary cases and verification

1.  **Value -99, Mode 0:**
    -   `abs(-99) = 99`. Output: `99`.
2.  **Value 99, Mode 0:**
    -   `abs(99) = 99`. Output: `99`.
3.  **Value 0, Mode 0:**
    -   `abs(0) = 0`. Output: `0`.
4.  **Value 50, Mode 1:**
    -   Guard passes. Contract says Mode 1 returns `-5`. Output: `-5`.
5.  **Value -50, Mode 1:**
    -   Guard passes. Contract says Mode 1 returns `-5`. Output: `-5`.
6.  **Value 100 (Out of Range):**
    -   CLI validation fails. Output: `invalid`.
7.  **Value -100 (Out of Range):**
    -   CLI validation fails. Output: `invalid`.
8.  **Mode 2 (Invalid Mode):**
    -   CLI validation fails. Output: `invalid`.
9.  **Helper Direct Call (Kani/Verifier):**
    -   Input: `-100, 0` -> Helper returns `None`.
    -   Input: `50, 2` -> Helper returns `None`.
    -   Input: `50, 0` -> Helper returns `Some(50)`.
10. **Empty/Whitespace Args:**
    -   `parse::<i32>()` fails on `""` or `" "`. Output: `invalid`.
11. **Leading Plus/Minus:**
    -   `+5`, `-5` are valid parses. Range check applies to parsed integer.
