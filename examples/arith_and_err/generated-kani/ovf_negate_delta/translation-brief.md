## Rust interface

**Public API:**
```rust
pub fn ovf_negate_delta(value: i32, mode: u8) -> Option<i32>
```

**CLI Entry Point (`main`):**
The `main` function in `src/main.rs` must:
1.  Validate `std::env::args()` contains exactly 3 items (program + 2 args).
2.  Parse the two string arguments into `i32` and `u8`.
3.  Call `ovf_negate_delta(value, mode)`.
4.  Print results to `stdout` based on the `Option<i32>` return.

**Responsibility Split:**
*   **Validation & I/O:** `main` (handling CLI args, parsing, printing).
*   **Logic & Guards:** `ovf_negate_delta` (range checks, mode filtering, safe negation).
*   **Computation:** Inside `ovf_negate_delta`.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments: `VALUE MODE`.
*   `VALUE`: Base-10 integer, optional leading `+` or `-`, digits only. Range allowed for CLI input validation is `-99..=99`.
*   `MODE`: Base-10 integer, value `0` or `1`. No whitespace.

**Parsing Rules:**
*   Malformed numbers (non-digit chars, empty string, trailing non-null after parse) result in `invalid`.
*   Numbers outside the specific validation range (`VALUE` outside `-99..=99`, `MODE` not `0/1`) result in `invalid`.
*   The helper `ovf_negate_delta` *also* validates range `-99..=99` and mode `0|1`. It returns `None` for any other input, even if called directly by a verifier.

**Output:**
*   **Success (Some):** Print `<value>\n` where `<value>` is the result of safe negation.
*   **Overflow/Blocked (None from helper):** Print `overflow\n`. This covers:
    *   Mode 1 (defined as overflow in contract).
    *   Value `-99..=99` but `checked_neg` fails (impossible for this range, but required by API spec).
*   **Invalid Args:** Print `invalid\n`.

**Exit Status:**
*   Always `0`.
*   `stderr` must be empty.

## Step-by-step implementation

1.  **Define Helper `ovf_negate_delta`:**
    *   Input: `value: i32`, `mode: u8`.
    *   Check 1: If `value < -99 || value > 99`, return `None`.
    *   Check 2: If `mode != 0 && mode != 1`, return `None`.
    *   Branch on `mode`:
        *   If `mode == 1`: Return `None` (contract-defined repair for C UB).
        *   If `mode == 0`: Call `value.checked_neg()`.
            *   If `Some(res)`, return `Some(res)`.
            *   If `None` (theoretical overflow for `i32::MIN`, but out of range check usually catches `-99..=99`), return `None`.

2.  **Implement `main`:**
    *   Get args via `std::env::args()`.
    *   Check length: If `len != 3`, print `"invalid\n"` and exit 0.
    *   Parse arg[1] (`VALUE`):
        *   Use `str.parse::<i32>()`.
        *   Note: Standard parser allows numbers outside `-99..=99`. We must validate the range *after* parsing or during a custom parse. Given the contract says "Validate... value range", and Kani calls helper directly with full i32, the CLI must enforce `-99..=99`.
        *   If parse fails OR `val < -99` OR `val > 99`, print `"invalid\n"` and exit 0.
    *   Parse arg[2] (`MODE`):
        *   Use `str.parse::<u8>()`.
        *   Standard parser for u8 only allows 0-255. We must validate it is exactly 0 or 1.
        *   If parse fails OR `m != 0 && m != 1`, print `"invalid\n"` and exit 0.
    *   Call `result = ovf_negate_delta(val, m)`.
    *   Match `result`:
        *   `Some(n)` -> `println!("{}", n)`
        *   `None` -> `println!("overflow")`

3.  **Refinement on Parsing:**
    The C code uses `strtol` and checks `*end != '\0'`. Rust's `str::parse` does strict parsing (no trailing garbage allowed). This is safer and compliant with "no whitespace" (implies no other chars) if we interpret the contract strictly. If the C code allowed trailing comments, Rust's parse would fail faster. Given "no whitespace", strict parse is correct.

## Rust ownership and safety decisions

*   **No Pointers/Borrows:** The program is stateless regarding memory management beyond local stack variables.
*   **`i32::checked_neg`:** This is the critical API. It returns `None` if the operation would overflow (i.e., for `i32::MIN`, `-2147483648`). For input range `-99..=99`, this will never overflow, but the contract requires using `checked_neg`.
*   **Mode Handling:** `mode` is `u8`. Comparison `mode != 0 && mode != 1` is safe. No casting needed for the logic branch if we treat `mode` as a discriminator.
*   **Range Checks:** Signed comparisons `value < -99` and `value > 99` are standard i32 arithmetic.

## Boundary cases and verification

| Input (`VALUE MODE`) | Helper Result | CLI Output | Reason |
| :--- | :--- | :--- | :--- |
| `10 0` | `Some(-10)` | `-10` | Normal negation |
| `-50 0` | `Some(50)` | `50` | Negative to positive |
| `99 0` | `Some(-99)` | `-99` | Max valid range |
| `-99 0` | `Some(99)` | `99` | Min valid range |
| `10 1` | `None` | `overflow` | Mode 1 repair |
| `10 2` | `invalid` (CLI) | `invalid` | Invalid mode CLI check |
| `100 0` | `invalid` (CLI) | `invalid` | Value out of range CLI check |
| `-100 0` | `invalid` (CLI) | `invalid` | Value out of range CLI check |
| `abc 0` | `invalid` (CLI) | `invalid` | Parse error |
| `10 abc` | `invalid` (CLI) | `invalid` | Mode parse error |
| `0 0` | `Some(0)` | `0` | Zero negation |
| `2147483648 0` | `None` (Helper) | `overflow` (if parsed as i64 then cast?) | Note: CLI parses as `i32`. `2147483648` overflows `i32` parse, so it triggers CLI "invalid". If passed directly to helper by verifier, it returns `None` because `value < -99 || value > 99`. |

**Verification Properties:**
1.  Helper returns `None` for all modes other than 0/1.
2.  Helper returns `None` for all values outside `-99..=99`.
3.  For `mode=0` and valid range, result is exactly `-value`.
4.  CLI never exits with non-zero status.
5.  CLI stderr is empty.
