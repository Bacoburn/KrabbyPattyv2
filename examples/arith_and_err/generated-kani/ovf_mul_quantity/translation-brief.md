## Rust interface

The crate root must expose:

```rust
pub fn ovf_mul_quantity(value: i32, mode: u8) -> Option<i32>
```

**Call Site:** The `main` function (or a dedicated `run` entry point) must call `ovf_mul_quantity` only after validating CLI arguments.

**Responsibility Split:**
*   **Parsing & Validation:** Occurs in `main`. It validates argument count, syntax, range (`-99..=99` for value, `0..=1` for mode).
*   **Computation:** Occurs inside `ovf_mul_quantity`. Uses `checked_mul` for mode 0. Returns `None` if inputs are out of spec or if mode is invalid. Explicitly returns `None` for Mode 1 to repair C's UB.
*   **Output:** Occurs in `main`. Prints "invalid", the computed integer, or "overflow" based on the helper's result and parsing status.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   No stdin consumption.

**Validation Rules (in `main`):**
1.  **Arg Count:** If `argc != 3`, print `invalid\n` and exit 0.
2.  **Value Argument (`argv[1]`):**
    *   Must be a valid base-10 integer with optional leading `+` or `-`.
    *   No trailing characters allowed.
    *   Parsed value must be in `[-99, 99]`.
3.  **Mode Argument (`argv[2]`):**
    *   Must be a valid base-10 integer.
    *   Must be exactly `0` or `1`.
    *   *Note:* The contract says mode other than 0 or 1 results in `None` from the helper, but `main` validation should reject non-0/1 modes as "invalid" because the CLI interface only supports these two specific modes. However, looking at the C code `parse_arg(..., 0, 1, ...)`, it strictly enforces 0 or 1. The Rust contract says "Validate ... supported mode in main". We will treat invalid modes in CLI as "invalid".

**Output Rules:**
*   **Valid Input, Mode 0, Success:** Print `Some(val * 25)` followed by `\n`. Exit 0.
*   **Valid Input, Mode 0, Overflow:** The contract implies `checked_mul` might return `None`? No, `value * 25` where `value \in [-99, 99]` fits in `i32` easily ($99 \times 25 = 2475$). However, the contract says "For a valid argument pair whose helper returns `None`, print `overflow`". Since Mode 0 always succeeds for valid inputs, this branch is technically unreachable for valid Mode 0 inputs unless we consider the *intent* of the original C bug. Wait, the prompt says "Scale the detail...". For Mode 0, it's safe. For Mode 1, it returns `None` by definition (repair).
*   **Valid Input, Mode 1:** Helper returns `None`. Print `overflow\n`. Exit 0.
*   **Invalid Input (Parsing/Range):** Print `invalid\n`. Exit 0.

**Exit Status:** Always 0.
**Stderr:** Empty.

## Step-by-step implementation

1.  **Implement `ovf_mul_quantity(value: i32, mode: u8) -> Option<i32>`:**
    *   Check if `value` is in `-99..=99`. If not, return `None`.
    *   Check if `mode` is `0` or `1`. If not, return `None`.
    *   **Branch Mode 0:**
        *   Calculate `rate = 25`.
        *   Compute `result = value.checked_mul(rate)`.
        *   Return `result` (it will be `Some` for valid range).
    *   **Branch Mode 1:**
        *   Return `None` directly (repairs C's UB path where `INT32_MAX * abs(val)` would overflow or behave unpredictably).

2.  **Implement `main` (or `run`):**
    *   Access CLI args via `std::env::args()`.
    *   Check if `.count() == 3` (including program name). If not, print `invalid\n` and return.
    *   Get `argv[1]` (value_str) and `argv[2]` (mode_str).
    *   **Parse Value:**
        *   Use `i32::from_str_radix` or manual parsing. The C code uses `strtol`. Rust's `parse::<i32>()` is sufficient but doesn't check for trailing chars strictly like `strtol` does if not careful? No, `parse` fails on trailing non-whitespace in some contexts? Actually `parse` requires the *entire* string to be consumed. So `"123a"` fails. This matches C's `end != '\0'`.
        *   Try `value: i32 = value_str.parse()`. On error, print `invalid\n`, exit 0.
        *   Check bounds: `if !(-99..=99).contains(&value) { print "invalid"; return; }`
    *   **Parse Mode:**
        *   Try `mode_u8: u8 = mode_str.parse()`. On error, print `invalid\n`, exit 0.
        *   Check if `mode_u8 != 0 && mode_u8 != 1`. If so, print `invalid\n`, exit 0. (Or let the helper handle it? Contract says "Validate ... supported mode in main". So explicit check is safer to distinguish "unsupported mode" from "value overflow" logically, though both result in specific outputs. The contract maps Mode 1 valid input to "overflow" output. It maps invalid modes to "invalid" output? "Validate the argument count, syntax, value range and supported mode in main... Print `invalid` ... for malformed or out-of-range arguments." An unsupported mode is out of range for the *supported* set. So yes, print `invalid`.
    *   **Call Helper:**
        *   `result = ovf_mul_quantity(value, mode_u8)`
    *   **Print Result:**
        *   If `result.is_some()`: print `{result.unwrap()}\n`
        *   If `result.is_none()`: print `overflow\n`

3.  **Refine Parsing (Optional but precise):**
    *   The C code checks if first char is not `+`, `-`, or digit. Rust's `parse()` handles this naturally.
    *   The C code allows `+`. Rust's `parse()` allows `+`.

## Rust ownership and safety decisions

*   **String Ownership:** CLI args are owned by the OS (via `std::env::args`). We hold `&str` slices temporarily. No long-lived borrows needed.
*   **Integer Parsing:** Use `i32::from_str_radix(..., 10)` or `<i32>::parse()`. This handles sign and digits safely without UB.
*   **Bounds Checking:** Explicit range checks (`-99..=99`) are required before calling the helper to match contract specs for "invalid" input handling, though the helper also checks this. Doing it in `main` allows distinguishing CLI errors from logic errors if needed, but the output is the same ("invalid"). The prompt says "Validate ... in main".
*   **Overflow Handling:** Use `checked_mul`. This prevents actual CPU overflow and maps to `None`.
*   **Type Conversion:** `mode_u8` is `u8`, matches `u8` param. `value` is `i32`. No unsafe casts needed.

## Boundary cases and verification

| Input (`VALUE MODE`) | Expected Output | Reason / Branch |
| :--- | :--- | :--- |
| `10 0` | `250` | Valid, Mode 0. $10 \times 25$. |
| `-10 0` | `-250` | Valid, Mode 0. $-10 \times 25$. |
| `99 0` | `2475` | Max positive value. |
| `-99 0` | `-2475` | Min negative value. |
| `100 0` | `invalid` | Value out of range in main. |
| `0 0` | `0` | Zero value. |
| `10 1` | `overflow` | Valid input, Mode 1 repair. |
| `10 2` | `invalid` | Mode out of supported range. |
| `10 abc` | `invalid` | Syntax error in mode. |
| `abc 0` | `invalid` | Syntax error in value. |
| `99 0` (with overflow logic check) | `2475` | Contract says Mode 0 uses `checked_mul`. It won't overflow here, so it returns `Some`. |
| *Hypothetical* `LargeVal 1` | `overflow` | If we allowed larger values for Mode 1 (we don't in main), helper returns None. |

**Properties to Check:**
1.  Helper returns `None` for all Mode 1 inputs within spec `-99..=99`.
2.  Helper returns `Some(val*25)` for all Mode 0 inputs within spec.
3.  Helper returns `None` for out-of-spec values/modes (even if CLI would have rejected them first).
4.  CLI prints `invalid` for any syntax error or out-of-bounds argument before calling helper.
5.  Exit code is always 0.
