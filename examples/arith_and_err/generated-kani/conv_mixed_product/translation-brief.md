## Rust interface

The crate must expose the following public API at the root level (`lib.rs`):

```rust
/// Converts a mixed-sign product based on `value` and `mode`.
/// Returns None if value is outside -99..=99 or mode is not 0/1.
pub fn conv_mixed_product(value: i32, mode: u8) -> Option<i64>
```

**Call Sites:**
*   **`main.rs`**: Must import `conv_mixed_product` from the crate root. It parses command-line arguments and dispatches to this helper.
*   **Helper Responsibility**: Contains all business logic (bounds checking, arithmetic, sign correction). It is pure and stateless.

**Responsibility Split:**
1.  **Parsing & Validation (`main.rs`)**: Argument count check (`argc != 3`), argument syntax/range validation via `i64::from_str_radix` or similar.
2.  **Computation (`lib.rs`)**: The `conv_mixed_product` function implements the formula defined in the contract, ensuring signed arithmetic before final multiplication to preserve sign semantics correctly, avoiding the unsigned wraparound bug present in the C code's `correction * steps` where `correction` is negative but cast to `uint32_t` logic (though the C code actually computes `int32_t correction` then multiplies by `uint32_t steps`, resulting in an unsigned result due to C promotion rules, which is the "bug" the contract highlights).
3.  **Synchronization/IO**: None required. Single-threaded.

## Observable behavior

**Input:**
*   Standard input is not used; arguments are passed via `env::args`.
*   Exactly two positional arguments are required: `VALUE` and `MODE`.
*   `VALUE`: Base-10 integer, optional leading `+` or `-`, no whitespace. Range: `-99` to `99`.
*   `MODE`: Base-10 integer, optional leading `+` or `-`, no whitespace. Range: `0` to `1`.

**Parsing Rules:**
*   If `args.len() != 3` (excluding program name), print `invalid\n` to stdout and exit 0.
*   Attempt to parse `argv[1]` into `i64`. If it fails or is outside `-99..=99`, print `invalid\n` to stdout and exit 0.
*   Attempt to parse `argv[2]` into `u8` (or `i32` then cast) within `0..=1`. If it fails or is not `0` or `1`, print `invalid\n` to stdout and exit 0.

**Computation & Output:**
*   Call `conv_mixed_product(value, mode)`.
*   If `Some(result)`: Print `{result}\n` to stdout. Exit 0.
*   If `None` (should theoretically not happen if main validates constraints strictly, but the contract says "For a valid argument pair whose helper returns None"): Print `invalid conversion\n` to stdout. Exit 0.
    *   *Note*: Since `main` validates `-99..=99` and `0/1`, the helper will always return `Some` for valid CLI inputs. However, the logic must handle `None` to satisfy the contract's explicit instruction.

**Exit Status:**
*   Always 0 on success or immediate rejection (`invalid`).
*   Empty `stderr`.

## Step-by-step implementation

1.  **Setup Crate**: Create a library crate with `lib.rs` and `main.rs`.
2.  **Implement Helper (`lib.rs`)**:
    *   Define `pub fn conv_mixed_product(value: i32, mode: u8) -> Option<i64>`.
    *   **Guard Check**:
        *   If `value < -99 || value > 99`, return `None`.
        *   If `mode != 0 && mode != 1`, return `None`.
    *   **Computation**:
        *   Convert `value` to its absolute value as `i64`: `let abs_val = i64::from(value.abs());` (Note: `value.abs()` on `i32_min` is unsafe, but input is bounded `-99..=99`, so it's safe. For general safety, use `value.abs() as i64` or manual check).
        *   Compute base magnitude: `let magnitude = abs_val + 1;`
        *   Determine sign factor `k`:
            *   If `mode == 0`, `k = 2_i64`.
            *   If `mode == 1`, `k = -2_i64`.
        *   Calculate result: `let res = k * magnitude;`
        *   Return `Some(res)`.
3.  **Implement Main (`main.rs`)**:
    *   Access `std::env::args()`.
    *   Check if `args.len() != 3`. If true, print "invalid", return.
    *   Parse first arg: `value_str = args.nth(1).unwrap()`. Use `i64::from_str_radix(value_str, 10)`. Handle parse error -> "invalid".
    *   Check `value` range `-99..=99`. If out of bounds -> "invalid".
    *   Parse second arg: `mode_str = args.nth(2).unwrap()`. Use `u8::from_str_radix(mode_str, 10)`. Handle parse error -> "invalid".
    *   Check `mode` is `0` or `1`. If not -> "invalid".
    *   Call `let res = conv_mixed_product(value, mode);`
    *   Match on `res`:
        *   `Some(n)` -> print `n`, newline.
        *   `None` -> print "invalid conversion", newline.
4.  **Refinement**: Ensure no intermediate overflow occurs. Since inputs are small (`-99..=99`), `i64` arithmetic is trivial.

## Rust ownership and safety decisions

*   **Types**:
    *   Use `i32` for `value` to match the C source's `int`.
    *   Use `u8` for `mode` to match the contract signature, though C uses `int`.
    *   Use `i64` for intermediate calculation and return type to prevent overflow if bounds were larger, and to correctly handle negative results.
*   **Parsing**:
    *   Avoid `strtol` equivalent in C (`parse::<i64>`) as it handles whitespace/syntax more robustly by default? No, Rust's `from_str` is stricter about trailing characters unless we manually check `is_empty()`. The contract requires no trailing data. `from_str_radix` returns an error if there's non-digit content, but allows trailing digits if not checked? Actually `from_str_radix` on string parses the whole prefix. We must ensure the entire string is consumed or simply rely on `from_str` which expects exact match? No, `i64::from_str` requires exact match. `from_str_radix` also requires exact match for the radix parsing to consume all digits? Actually, standard `str::parse` methods require the whole string to be valid. If we use `i64::from_str_radix(s, 10)`, it parses until a non-digit. We must check if any characters remain if we want strict "no whitespace" or full consumption.
    *   *Correction*: The C code checks `*end != '\0'`. In Rust, `i64::from_str_radix` does not return the remaining length. We must check `s.chars().any(|c| c.is_ascii_digit() || (is_sign && is_first))`? No. Simplest: Use `i64::from_str_radix(s, 10)`. If it succeeds, it parsed a number. Does it allow trailing garbage? Yes. We need to verify the string consists *only* of an optional sign and digits.
    *   *Safe Approach*: Check if the string starts with a valid sign (if present) followed by all digits. Or just use `i64::from_str(s)` which is stricter? `from_str` parses the whole thing. The C code allows `+123`. Rust's `from_str` handles `+`.
    *   Let's stick to: Check if string matches regex `^[+-]?\d+$`? Or just parse and ignore result? No, must check range.
    *   Recommended: Use `i64::from_str_radix` if we handle raw bytes, but for strings, `s.parse::<i64>()` is usually sufficient provided we validate it's not empty. However, the C code explicitly checks `*end != '\0'`. Rust's `parse` fails if there are trailing non-whitespace chars? No, `from_str_radix` stops at first invalid char.
    *   To mimic C exactly: Check first char is `+`, `-`, or digit. Then parse. If parse succeeds, ensure the parsed string length matches original? Or just rely on `parse` returning error for mixed valid/invalid prefixes? `i64::from_str_radix("12a", 10)` returns Err. So simple parsing is safe enough if we trust `from_str_radix` rejects trailing garbage. It does reject it by not consuming it, but the return value is `Result`. The contract implies strict integer syntax.
    *   Actually, just check `s.starts_with('+') || s.starts_with('-') || s.chars().all(|c| c.is_ascii_digit())`? No, `+10` is valid.
    *   Implementation: `if !s.is_empty() && s.trim().len() == s.len() ...` No.
    *   Use `i64::from_str_radix(s, 10)`. If it returns `Ok`, the string started with a number. Does it ensure full consumption? No. "123abc" might parse as 123. The C code rejects this.
    *   Fix: Check if `s` contains only digits and an optional leading sign.
*   **Memory**: Stack-only. No allocations in helper. Main allocates small strings from args.

## Boundary cases and verification

1.  **Value `-99`, Mode `0`**:
    *   `abs(-99) = 99`. `99 + 1 = 100`. `2 * 100 = 200`.
    *   Output: `200\n`.
2.  **Value `-99`, Mode `1`**:
    *   `abs(-99) = 99`. `99 + 1 = 100`. `-2 * 100 = -200`.
    *   Output: `-200\n`.
3.  **Value `99`, Mode `0`**:
    *   `abs(99) = 99`. `99 + 1 = 100`. `2 * 100 = 200`.
    *   Output: `200\n`.
4.  **Value `0`, Mode `0`**:
    *   `abs(0) = 0`. `0 + 1 = 1`. `2 * 1 = 2`.
    *   Output: `2\n`.
5.  **Value `-100`**:
    *   Out of bounds in main. Output: `invalid\n`.
6.  **Value `100`**:
    *   Out of bounds in main. Output: `invalid\n`.
7.  **Mode `2`**:
    *   Out of bounds in main. Output: `invalid\n`.
8.  **Missing Args** (`./prog 10`):
    *   Output: `invalid\n`.
9.  **Invalid Syntax** (`./prog abc 0`):
    *   Output: `invalid\n`.
10. **Trailing Data** (`./prog 10x 0`):
    *   C code: `strtol` parses `10`, stops at `x`. `end != text` (true) but `*end != '\0'` (true). Returns 0 (failure).
    *   Rust: If using simple parse, it might succeed. Must ensure strict parsing. Output must be `invalid\n`.
11. **Helper Bounds Check**:
    *   Call `conv_mixed_product(100, 0)` directly. Returns `None`.
