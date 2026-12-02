## Rust interface

The program exposes exactly one public function and a `main` entry point. No other public items are required.

**Public Function:**
```rust
pub fn dangling_return_local(value: i32, mode: u8) -> Option<i32>
```
*   **Callers:** Must be called from `main`.
*   **Responsibilities:**
    *   **Validation:** Check `value` is in `-99..=99` and `mode` is `0` or `1`. Return `None` if invalid.
    *   **Computation:** Compute `value + 7`. In "Mode 1" (which corresponds to the C UB path), still return `Some(value + 7)` as the repaired result. Do not attempt to access stack memory after a helper returns.
    *   **Synchronization/IO:** None directly. I/O is handled in `main`.

**Main Function:**
```rust
fn main() {
    // 1. Parse exactly two CLI args.
    // 2. Validate ranges.
    // 3. Call dangling_return_local.
    // 4. Print result or "invalid".
}
```

## Observable behavior

**Input Consumption:**
*   Reads `std::env::args()`.
*   Expects exactly 3 arguments: `argv[0]` (program name), `argv[1]` (value string), `argv[2]` (mode string).
*   If `argc != 3`, the program outputs `invalid\n` and exits `0`.
*   **Parsing Rules (derived from C `parse_arg`):**
    *   Each argument is parsed as a base-10 integer.
    *   Allows optional leading `+` or `-`.
    *   No whitespace allowed inside the number string.
    *   Must consume the entire string (no trailing characters).
    *   **Value (`argv[1]`):** Must be in range `[-99, 99]`.
    *   **Mode (`argv[2]`):** Must be in `[0, 1]`.
*   **Invalid Input:** Any parsing failure (bad format, out of range) results in printing `invalid\n` to stdout and exiting with code `0`.

**Output:**
*   **Success Path:** Prints the computed integer (`value + 7`) followed by a newline (`\n`).
*   **Failure Path:** Prints `invalid` followed by a newline (`\n`).
*   **Exit Status:** Always `0` for both success and failure paths.
*   **Stderr:** Empty in all cases.

**Computed Values:**
*   For valid inputs, result is always `value + 7`.
*   Mode 1 (C UB path) returns the same value as Mode 0 in Rust.

## Step-by-step implementation

1.  **Setup:** Create a standalone Rust project (e.g., `dangling_return_local`). Define the public function `dangling_return_local` and a private `main`.
2.  **Argument Parsing:**
    *   Import `std::env`.
    *   Retrieve arguments via `env::args()`.
    *   Convert to a vector or iterator slice. Check length is exactly 3. If not, print `"invalid\n"` and return `0`.
    *   Take `argv[1]` as `value_str` and `argv[2]` as `mode_str`.
3.  **Validation Logic:**
    *   Implement a helper or inline logic to parse strings safely within specific bounds.
    *   **Parse Value:**
        *   Check if `value_str` is empty. If so, return invalid.
        *   Use `i32::from_str_radix(value_str, 10)` or manual parsing to handle optional sign and digits. Note: C code explicitly checks for non-digit/non-sign start characters first (`*text != '+' && ...`). Rust's `str::parse` handles signs but might accept leading whitespace if not careful, so ensure strict matching or trim/check manually. The C code rejects strings with trailing content. Use `value_str.parse::<i32>().ok()` but verify it covers the exact same edge cases?
        *   *Correction:* C's `strtol` allows trailing non-digit characters if they are ignored? No, C code checks `*end != '\0'`. So Rust must ensure the *entire* string is a valid integer.
        *   Check if parsed `value` is in `-99..=99`. If not, invalid.
    *   **Parse Mode:**
        *   Parse `mode_str` as `u8` (or `i32` then cast). Must be 0 or 1.
        *   C code range `0` to `1`.
    *   If either parse fails or is out of bounds, print `"invalid\n"` and exit `0`.
4.  **Computation (`dangling_return_local`):**
    *   Call `dangling_return_local(value as i32, mode as u8)`.
    *   Inside the function:
        *   Check preconditions: `value` in `-99..=99` and `mode` in `0..=1`. If not, return `None`. (Note: Main already validated this, but the contract says the function accepts these ranges and returns None outside. It's safer to keep validation inside or rely on main. The prompt says "Accept values... Return None for any value... outside". This implies the function itself should handle it or just trust the caller? Usually, contracts imply the function is the source of truth. I will put the check in the function).
        *   **Mode 0:** Return `Some(value + 7)`.
        *   **Mode 1:** The C code dereferences a dangling pointer (`*make_reading(value)`). This is UB. The contract requires using the "repaired result": `value + 7`. So return `Some(value + 7)`.
    *   Return the `Option<i32>`.
5.  **Output Handling:**
    *   Match on the result of `dangling_return_local`:
        *   `Some(n)` -> print `"{n}\n"`.
        *   `None` -> print `"invalid\n"`.
6.  **Exit:** Return `0` from main (implicit in Rust, or explicit `std::process::exit(0)` if needed, but normal return is fine).

## Rust ownership and safety decisions

*   **Pointer Safety:** The C code has a classic dangling pointer bug: returning `&local` from a local variable. In Rust, this is impossible by design (Stack overflow/Erase borrows compiler errors). We do not need raw pointers or unsafe blocks.
*   **Memory Management:** Use `String` for argument parsing. No manual allocation/deallocation needed. Drop happens automatically at end of scope.
*   **Type Conversions:**
    *   CLI args are `String`. Convert to `i32` using `str::parse`.
    *   `mode` is `u8` in Rust interface, but C uses `int`. The contract specifies `u8`. Validation must ensure it is 0 or 1.
    *   Arithmetic: `value + 7` fits in `i32` given the input constraints `-99..=99`. No overflow checking is strictly necessary for correctness within these bounds, but using checked arithmetic (`checked_add`) is safer practice, though standard `+` is fine here as it won't overflow.
*   **Bounds Checking:** Explicit checks for `-99 <= value <= 99` and `mode == 0 || mode == 1`.
*   **Invalid State Representation:** Return `None` from the public function to indicate invalid arguments or failed validation.

## Boundary cases and verification

| Input (Value Mode) | Expected Output | Branch/Invariant Tested |
| :--- | :--- | :--- |
| `0 0` | `7` | Basic success, mode 0 path. |
| `0 1` | `7` | Repair of UB mode 1 path. |
| `-99 0` | `-92` | Min valid value. |
| `99 0` | `106` | Max valid value. |
| `-100 0` | `invalid` | Value below min range. |
| `100 0` | `invalid` | Value above max range. |
| `0 2` | `invalid` | Mode above max range. |
| `0 -1` | `invalid` | Mode negative (parsed as large u8 or error). |
| `10` | `invalid` | Missing second argument. |
| `10 5 10` | `invalid` | Extra arguments. |
| `abc 0` | `invalid` | Non-numeric value. |
| `10 abc` | `invalid` | Non-numeric mode. |
| `10 01` | `invalid` (depending on parser) | Leading zero handling? C's `strtol` handles leading zeros as octal *if* not strictly decimal? Wait, C code uses `strtol(text, &end, 10)`. Base 10 explicitly ignores leading zeros' special meaning. So `10 01` should parse mode as `1`? No, `strtol("01", ..., 10)` returns `1`. Does it accept trailing? No. Does it accept leading? Yes. The C code checks `*text != '+' && *text != '-' && (*text < '0' || *text > '9')`. It does *not* reject leading zeros. So `10 01` -> Value 10, Mode 1 -> Output `17`. |
| `+10 0` | `17` | Explicit positive sign. |
| `-10 0` | `-3` | Negative value. |
| `99 1` | `106` | Max valid mode 1. |

**Properties to Verify:**
1.  **Repaired Behavior:** Mode 1 must behave identically to Mode 0 regarding the numerical output (`value + 7`).
2.  **Strict Parsing:** Inputs with trailing non-digit characters (e.g., `10x 0`) must be rejected as invalid.
3.  **Empty Args:** Empty string for value or mode should be handled as invalid (C code: `*text` dereference on empty string? C code assumes valid pointers from argv. If `argv[1]` is empty string `""`, `*text` is `\0`. The check `(*text < '0' || *text > '9')` catches `\0` (ASCII 0) as less than `'0'` (48). So it returns 0 (failure). Rust must match this: empty strings are invalid.
