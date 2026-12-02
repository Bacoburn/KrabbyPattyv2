## Rust interface

The crate root must expose the following public API. This is the only contract-bound interface.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    BadNumber,
}

/// Core logic. Validates bounds and mode, then computes result or error.
/// Must be called by `main`.
pub fn err_parse_trailing(value: i32, mode: u8) -> Result<i32, Error>
```

**Calling Convention:**
*   `main` parses CLI args (two base-10 integers), validates them as valid integers within specific ranges, then calls `err_parse_trailing`.
*   The function itself performs its own bounds and mode checks.

## Observable behavior

**Input Consumption:**
*   Standard Input/Arguments: Reads exactly two command-line arguments (`argv[1]` and `argv[2]`).
*   Argument Format: Base-10 integer, optional leading `+` or `-`, no whitespace, strictly decimal digits following the sign. No trailing characters allowed in CLI args (unlike the helper's tolerance for "trailing junk" which is actually *rejected* by `parse_arg` in C via `*end != '\0'`).
    *   *Correction on Contract vs C:* The contract says "Mode 1 appends an invalid suffix and returns `Error::BadNumber`". However, the C code `compute` generates a string with suffix `'x'` internally. The CLI `parse_arg` strictly rejects non-numeric trailing chars in input. The Helper `err_parse_trailing` takes *raw* `i32/u8`. The contract description "Mode 1 appends an invalid suffix" refers to the internal logic of `compute` in C, but the Rust helper signature receives primitive types. The helper must emulate the *outcome* of that C path: Mode 1 always fails with `BadNumber`.
*   Argument Count: Exactly 2 arguments required. Any other count is "invalid".

**Output and Exit Status:**
*   **Success (`Ok(i32)`):** Prints the integer followed by `\n` to stdout. Exit status 0.
*   **Mode 1 Error (`Err(BadNumber)`):** Prints `bad number\n` to stdout. Exit status 0.
*   **Invalid Input (Range/Mode out of bounds in helper OR CLI parsing failure):** Prints `invalid\n` to stdout. Exit status 0.
*   **Stderr:** Empty.

**CLI Validation Logic:**
1.  Check `argc == 3`. If not, print `invalid\n`, exit 0.
2.  Parse `argv[1]` as signed integer. Must be strictly within `-99..=99`. Must contain *only* digits (and optional sign). No trailing chars.
3.  Parse `argv[2]` as unsigned/small integer. Must be strictly within `0..=1`. Must contain only digits. No trailing chars.
4.  If parsing fails or ranges are violated, print `invalid\n`, exit 0.

**Helper Logic (`err_parse_trailing`):**
1.  Check `value` is in `-99..=99`. If not, return `Err(InvalidInput)`.
2.  Check `mode` is `0` or `1`. If not, return `Err(InvalidInput)`.
3.  If `mode == 1`, return `Err(BadNumber)`.
4.  If `mode == 0`, return `Ok(value)`.

## Step-by-step implementation

1.  **Define Error Enum:**
    Create `src/lib.rs`. Define `pub enum Error { InvalidInput, BadNumber }` with `Debug, PartialEq, Eq`.

2.  **Implement `err_parse_trailing`:**
    *   **Signature:** `pub fn err_parse_trailing(value: i32, mode: u8) -> Result<i32, Error>`
    *   **Guard 1 (Value):** Check if `value < -99` or `value > 99`. If true, return `Err(Error::InvalidInput)`.
    *   **Guard 2 (Mode):** Check if `mode != 0 && mode != 1`. If true, return `Err(Error::InvalidInput)`.
    *   **Logic Branch:**
        *   If `mode == 1`: Return `Err(Error::BadNumber)`.
        *   If `mode == 0`: Return `Ok(value)`.
    *   *Note:* The order of checks matters. Value check first, then mode check, then mode logic.

3.  **Implement `main` in `src/main.rs`:**
    *   Import `err_parse_trailing` from the crate root.
    *   Access `std::env::args()`. Convert to iterator or slice.
    *   **Arg Count Check:** If arguments length is not 3 (program name + 2 args), print `"invalid"` and exit with status 0 (`std::process::exit(0)`).
    *   **Parse Value (`argv[1]`):**
        *   Use `i32::from_str_radix(&arg, 10)`.
        *   This automatically handles sign. If parsing fails (invalid chars), treat as invalid input.
        *   Check range: `val < -99 || val > 99`. If out of range, print `"invalid"` and exit 0.
    *   **Parse Mode (`argv[2]`):**
        *   Use `u8::from_str_radix(&arg, 10)` or `i32` then cast. Note: `u8::from_str_radix` works for `0..=255`. Since mode is limited to 0/1 in helper, we can parse as `u8` or `i32`. Let's use `i32` first for consistency, then check if it fits in `u8` and is 0 or 1.
        *   Actually, simpler: Parse as `u64` or `i32`. If parsing fails, print `"invalid"` and exit 0.
        *   Check if parsed value is 0 or 1. If not, print `"invalid"` and exit 0. Cast to `u8`.
    *   **Call Helper:**
        *   `match err_parse_trailing(parsed_value, parsed_mode) { ... }`
    *   **Handle Result:**
        *   `Ok(v)`: Print `v`, then newline. Exit 0.
        *   `Err(Error::BadNumber)`: Print `"bad number"`, then newline. Exit 0.
        *   `Err(Error::InvalidInput)`: Print `"invalid"`, then newline. Exit 0.

4.  **Edge Case Handling in CLI:**
    *   Trailing whitespace in args is handled by `from_str_radix` failing if non-digit/non-sign chars are present? No, `from_str_radix` requires the *entire* string to be consumed. If there is trailing whitespace or junk, `from_str_radix` will return an error. This matches C's `*end != '\0'` check in `parse_arg`.
    *   Empty strings: `from_str_radix` returns error. Treated as "invalid".

## Rust ownership and safety decisions

*   **Memory Safety:** No heap allocation is strictly required for the core logic. Strings from CLI are owned by `Args` iterator/borrowed until end of scope.
*   **Integers:** Use native `i32` and `u8`.
    *   C used `int32_t` and `long` (for strtol). Rust `i32` matches `int32_t`.
    *   Overflow in CLI parsing: `from_str_radix` returns `Err` on overflow, which we treat as "invalid". This is safe.
*   **Bounds Checking:** Explicit integer comparisons for `-99..=99` and `0..=1`. No wrapping issues expected since inputs are validated before use in helper or arithmetic (helper doesn't do arithmetic, just identity or error).
*   **String Handling:** Use `std::env::args()`. Do not use `CString` or complex FFI. Pure Rust CLI interaction is sufficient and safer.
*   **Trait Imports:** `std::str::FromStr`, `std::process::exit`, `std::env::args`.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0, Positive:**
    *   Input: `arg "50" "0"`
    *   CLI Parse: Val=50 (in range), Mode=0 (valid).
    *   Helper: Returns `Ok(50)`.
    *   Output: `50\n`
    *   Branch: Helper mode == 0.

2.  **Valid Mode 0, Negative:**
    *   Input: `arg "-99" "0"`
    *   CLI Parse: Val=-99 (in range), Mode=0 (valid).
    *   Helper: Returns `Ok(-99)`.
    *   Output: `-99\n`

3.  **Valid Mode 1 (Bad Number):**
    *   Input: `arg "50" "1"`
    *   CLI Parse: Val=50 (in range), Mode=1 (valid).
    *   Helper: Returns `Err(BadNumber)`.
    *   Output: `bad number\n`

4.  **Mode Out of Range:**
    *   Input: `arg "50" "2"`
    *   CLI Parse: Mode=2. Fails mode check (must be 0 or 1).
    *   Output: `invalid\n`
    *   Note: The contract says helper checks mode `!= 0 && != 1`. If we pass the CLI validation for mode, we must ensure CLI only allows 0/1. If CLI allows other values and passes to helper, helper rejects. Here, CLI rejects "2" immediately as invalid input.

5.  **Value Out of Range (High):**
    *   Input: `arg "100" "0"`
    *   CLI Parse: Val=100. Fails range check `> 99`.
    *   Output: `invalid\n`

6.  **Value Out of Range (Low):**
    *   Input: `arg "-100" "0"`
    *   CLI Parse: Val=-100. Fails range check `< -99`.
    *   Output: `invalid\n`

7.  **Invalid Character in Value:**
    *   Input: `arg "5a0" "0"`
    *   CLI Parse: `from_str_radix("5a0", 10)` fails.
    *   Output: `invalid\n`

8.  **Trailing Junk in Value (C Behavior Emulation):**
    *   Input: `arg "50x" "0"`
    *   CLI Parse: `from_str_radix("50x", 10)` fails because 'x' is not a decimal digit.
    *   Output: `invalid\n`

9.  **Empty Args:**
    *   Input: `arg "" "0"`
    *   CLI Parse: `from_str_radix("", 10)` fails.
    *   Output: `invalid\n`

10. **Non-integer Mode:**
    *   Input: `arg "50" "1.0"`
    *   CLI Parse: `from_str_radix("1.0", 10)` fails.
    *   Output: `invalid\n`

11. **Wrong Arg Count:**
    *   Input: `arg "50"`
    *   Check `argc != 3`.
    *   Output: `invalid\n`

12. **Kani/Verifier Direct Calls:**
    *   Call `err_parse_trailing(100, 0)`: Returns `Err(InvalidInput)` due to value > 99.
    *   Call `err_parse_trailing(50, 2)`: Returns `Err(InvalidInput)` due to mode != 1.
    *   Call `err_parse_trailing(i32::MAX, 0)`: Returns `Err(InvalidInput)`.
