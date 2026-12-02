## Rust interface

*   **Public Helper**: `pub fn ovf_shift_scale(value: i32, mode: u8) -> Option<i32>`
    *   Called directly by the Kani verifier across full input domains.
    *   Must clamp/validate inputs internally before computation.
*   **Main Entry**: `fn main()`
    *   Responsible for CLI parsing, argument count validation, and delegating to `ovf_shift_scale`.
    *   Determines output string ("overflow", "invalid", or the integer value) and exit code.
*   **Scope**: All logic in `src/main.rs` (standalone binary).

## Observable behavior

*   **Input**: Exactly two command-line arguments (`argv[1]`, `argv[2]`).
    *   Format: Base-10 integer, optional leading `+` or `-`, no surrounding whitespace.
    *   `argv[1]` (Value): Range `-99..=99`.
    *   `argv[2]` (Mode): Range `0..=1`.
*   **Validation Failure (`invalid`)**:
    *   `argc != 3`.
    *   Parse error in either argument (non-digit chars, empty string, out of range).
    *   Output: `println!("invalid")`. Exit status 0.
*   **Helper Returns `None` (`overflow`)**:
    *   Condition: Mode is 1 (undefined behavior in C, repaired to overflow here) OR Mode is 0 but the result of `2 * abs(value)` exceeds `i32::MAX` (though with range `-99..=99`, this specific arithmetic overflow never happens for valid inputs, the guard must exist).
    *   Output: `println!("overflow")`. Exit status 0.
*   **Success**:
    *   Condition: Valid inputs, Mode 0, result is representable.
    *   Computation: `Some(2 * value.abs())`.
    *   Output: `println!("{}", result)`. Exit status 0.
*   **Error Handling**: All errors print to stdout. No stderr usage specified. Always exit 0.

## Step-by-step implementation

1.  **Implement `ovf_shift_scale`**:
    *   **Input Validation**:
        *   If `value < -99 || value > 99`, return `None`.
        *   If `mode != 0 && mode != 1`, return `None`.
    *   **Mode 1 Path**:
        *   If `mode == 1`, return `None` immediately (repairing the C UB).
    *   **Mode 0 Path**:
        *   Compute absolute value: `let abs_val = value.abs();`. Note: `i32::abs()` is safe for `-99..=99` as it doesn't hit `i32::MIN`.
        *   Check multiplication safety: `let result = abs_val.checked_mul(2);`.
            *   If `result.is_none()`, return `None`.
            *   Let `res = result.unwrap()`.
        *   Return `Some(res)`.

2.  **Implement `main`**:
    *   **Argument Count Check**:
        *   If `env::args().count() != 3`, print `"invalid"` and return (or exit).
    *   **Parse Value (`argv[1]`)**:
        *   Get string from first argument.
        *   Use `str::parse::<i32>()`.
        *   Check if parse fails OR if the parsed value is outside `-99..=99`.
        *   If fail/invalid, print `"invalid"` and return.
    *   **Parse Mode (`argv[2]`)**:
        *   Get string from second argument.
        *   Use `str::parse::<u8>()`.
        *   Check if parse fails OR if the parsed value is outside `0..=1`.
        *   If fail/invalid, print `"invalid"` and return.
    *   **Call Helper**:
        *   Call `ovf_shift_scale(value, mode)`.
    *   **Handle Result**:
        *   If `None`, print `"overflow"`.
        *   If `Some(val)`, print `"{val}"`.

3.  **Constraints & Order**:
    *   Validation must happen *before* calling the helper in `main` to maintain the specific "invalid" vs "overflow" distinction required by the contract (even though the helper also returns None for out-of-bounds, the CLI spec dictates "invalid" for parse/range errors).

## Rust ownership and safety decisions

*   **String Parsing**: Use `std::str::FromStr` (`parse()`). This handles the base-10 logic and sign checks natively. It is stricter than C's `strtol` in some edge cases (like leading zeros if not desired, but standard parse allows them) but fits the "no whitespace" requirement implicitly by parsing the whole string token.
*   **Integer Arithmetic**:
    *   Use `i32::abs()` for magnitude. Since input is clamped to `-99..=99`, `value.abs()` cannot underflow/wrap around `i32::MIN`.
    *   Use `checked_mul(2)` to satisfy the contract requirement explicitly, even though range guarantees prevent actual overflow for valid inputs. This ensures the helper behaves correctly if called directly by Kani with larger values.
*   **Option Semantics**:
    *   `None` represents both "invalid mode" and "computational overflow/UB". The caller (`main`) distinguishes between CLI errors ("invalid") and logical failure ("overflow").
*   **No Allocations**: Avoid `String` allocations where possible; use `&str` from `args()` iterator.

## Boundary cases and verification

*   **Helper Input Ranges**:
    *   `value = -99`, `mode = 0`: Returns `Some(198)`. (Min valid abs, even result).
    *   `value = 99`, `mode = 0`: Returns `Some(198)`. (Max valid abs).
    *   `value = -100`, `mode = 0`: Returns `None`. (Out of bounds check).
    *   `value = 0`, `mode = 0`: Returns `Some(0)`. (Zero case).
    *   `mode = 1`: Always `None` regardless of value. (UB Repair).
    *   `mode = 2`: Returns `None`. (Invalid mode check).
*   **CLI Boundaries**:
    *   `argv[1] = "-99"`: Valid.
    *   `argv[1] = "99"`: Valid.
    *   `argv[1] = "-100"`: Prints "invalid".
    *   `argv[2] = "0"`: Valid mode.
    *   `argv[2] = "1"`: Valid mode (triggers overflow/UB path).
    *   `argv[2] = "2"`: Prints "invalid".
    *   Empty `argv`: Prints "invalid" (argc != 3).
*   **Kani Verification**:
    *   The verifier must call `ovf_shift_scale(i32::MIN, u8::MAX)` to ensure internal guards handle extreme values correctly without panicking.
    *   Ensure `mode == 1` always yields `None`.
