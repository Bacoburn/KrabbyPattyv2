## Rust interface

```rust
/// Public entry point for verification and CLI usage.
pub fn ovf_counter_increment(value: i32, mode: u8) -> Option<i32>
```

**Callers:**
*   `main` must call this helper to compute the result.
*   The Kani verifier may call this function directly with any valid/invalid `i32` and `u8`.

**Responsibility Split:**
*   **Parsing & Validation:** `main` (CLI only). The helper assumes validated inputs are *not* guaranteed; it must return `None` for invalid ranges/modes as per contract.
*   **Computation:** `ovf_counter_increment`.
*   **Synchronization:** None (single-threaded, pure function).
*   **Output:** `main` handles formatting and printing to `stdout`.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   **Format:** Base-10 integer. Optional leading sign (`+` or `-`). No whitespace.
*   **Parsing Logic:** Mimics C `parse_arg`.
    *   Rejects strings starting with characters other than `+`, `-`, or `0-9`.
    *   Uses `strtol` equivalent (e.g., `i32::from_str` or manual parsing) and ensures the entire string is consumed (no trailing non-newline/non-null characters, though CLI args don't have nulls in Rust `&str`).
    *   **Range Checks:**
        *   `value`: Must be in `-99..=99`.
        *   `mode`: Must be in `0..=1`.
*   **Argument Count:** If `argc != 3`, print `invalid`.

**Output Behavior:**
*   **Success (Valid inputs, result exists):** Print the `i32` result followed by `\n`.
    *   Example: `value=5, mode=0` -> `6`.
    *   Example: `value=-99, mode=0` -> `100`.
*   **Helper Returns `None` (Valid inputs, repair condition):** Print `overflow` followed by `\n`.
    *   Triggered when `mode != 0` (i.e., `1`) OR `value` is out of range `-99..=99`.
*   **Input Invalid:** Print `invalid` followed by `\n`.
    *   Triggered if arg count != 3, parsing fails, or values are out of specified CLI ranges (`-99..=99` for value, `0..=1` for mode).
*   **Exit Status:** Always `0`.
*   **Stderr:** Empty.

**Defined Repair vs C UB:**
*   C Code: `mode == 1` sets `sequence = INT32_MAX`, then `++sequence` causes signed integer overflow (UB).
*   Rust Contract: `ovf_counter_increment` returns `None` for any mode other than 0 or 1. This maps to the CLI printing `overflow`. Note that the contract also says return `None` if value is outside `-99..=99`.

## Step-by-step implementation

1.  **Implement Helper `ovf_counter_increment`:**
    *   **Input Check:**
        *   If `value < -99 || value > 99`, return `None`.
        *   If `mode != 0 && mode != 1`, return `None`.
    *   **Computation (Mode 0):**
        *   Compute `abs_value = value.unsigned_abs()` or `value.abs()`. Note: `i32::abs()` is safe because `value` is constrained to `-99..=99`, so no overflow on negation of `i32::MIN`.
        *   Calculate `next_val = abs_value.checked_add(1).unwrap()`. Since max input is 99, `99 + 1 = 100`, which fits in `i32`. The "Signed Overflow" title refers to the potential future extension or the conceptual bug in C if the range were larger. However, with the current constraint `-99..=99`, `checked_add(1)` will never panic or return `None` inside the helper *if* the mode check passes.
        *   Wait, re-read contract: "Mode 0 returns `Some(value.abs() + 1)`." and "Use `checked_add(1)` for the next sequence number."
        *   Since inputs are bounded `-99..=99`, `abs(value) <= 99`. `99 + 1 = 100`. No overflow possible here. The `None` case for Mode 0 is technically unreachable with these specific bounds unless the contract implies verifying the *logic* of `checked_add`. We must use `checked_add(1)` as per instruction.
        *   Return `Some(next_val)`.
    *   **Computation (Mode 1):**
        *   Return `None` (as per contract repair for undefined behavior).

2.  **Implement `main`:**
    *   Check `std::env::args().count() != 3 + 1` (including program name) or use `std::env::args().nth(1)` and `.nth(2)` to ensure exactly two arguments exist. If not, print `"invalid\n"` and exit 0.
    *   **Parse Value:**
        *   Get string `s_val = args[1]`.
        *   Validate syntax: `!s_val.starts_with('+') && !s_val.starts_with('-') && !s_val.chars().next().map_or(false, |c| c.is_ascii_digit())` -> Invalid.
        *   Parse integer: `let value: i32 = s_val.parse().map_err(|_| "invalid")?`.
        *   Check range: `if value < -99 || value > 99 { print_invalid(); return; }`.
    *   **Parse Mode:**
        *   Get string `s_mode = args[2]`.
        *   Validate syntax similarly.
        *   Parse integer: `let mode_i32: i32 = s_mode.parse().map_err(|_| "invalid")?`.
        *   Check range: `if mode_i32 < 0 || mode_i32 > 1 { print_invalid(); return; }`.
        *   Cast to `u8`: `let mode = mode_i32 as u8`.
    *   **Call Helper:**
        *   `let result = ovf_counter_increment(value, mode);`
    *   **Output:**
        *   Match `result`:
            *   `Some(n)` -> `println!("{}", n)`.
            *   `None` -> `println!("overflow")`.

## Rust ownership and safety decisions

*   **Pointers/Borrows:** No raw pointers or manual allocations. Use `std::string::String` via `format!` or `to_string()` if needed, but direct printing is sufficient.
*   **Initialization:** Local variables are initialized by parsing or assignment. No uninitialized memory risks.
*   **Ownership:** Strings from CLI args (`&str`) have the same lifetime as `main`'s arguments. Ownership does not need to move.
*   **Safe Types:**
    *   `i32` for value and internal computations.
    *   `u8` for mode (enforces valid mode range if constructed correctly, but contract requires validation in helper).
    *   `Option<i32>` for the result to handle the "undefined behavior" repair path safely without panicking or returning garbage.
*   **Bounds/Conversions:**
    *   `abs()` on `i32` is safe because we validate `value != i32::MIN`.
    *   `checked_add(1)` is used per contract to demonstrate safe arithmetic, even though overflow is impossible given the `-99..=99` input constraint. This aligns with the "Signed Overflow" theme of the exercise.
    *   Casting `i32` (from parsing) to `u8` for mode should only happen after range validation (`0..=1`).

## Boundary cases and verification

*   **Helper Direct Calls (Kani):**
    *   `value = 99, mode = 0`: `abs(99)+1 = 100`. Returns `Some(100)`.
    *   `value = -99, mode = 0`: `abs(-99)+1 = 100`. Returns `Some(100)`.
    *   `value = 100, mode = 0`: Out of range. Returns `None`. CLI prints `overflow`.
    *   `value = -100, mode = 0`: Out of range. Returns `None`. CLI prints `overflow`.
    *   `value = 50, mode = 1`: Invalid mode. Returns `None`. CLI prints `overflow`.
    *   `value = 50, mode = 2`: Invalid mode. Returns `None`. CLI prints `overflow`.
    *   `value = 0, mode = 0`: `abs(0)+1 = 1`. Returns `Some(1)`.

*   **CLI Boundary Cases:**
    *   `argv` count != 3: Prints `invalid`.
    *   `VALUE = "abc"`: Parse error. Prints `invalid`.
    *   `VALUE = "+99"`: Valid. `value=99`. Returns `Some(100)`.
    *   `VALUE = "-99"`: Valid. `value=-99`. Returns `Some(100)`.
    *   `VALUE = "100"`: Range check fails in `main`. Prints `invalid` (because CLI validation is stricter than helper? No, contract says: "Validate the argument count... value range... in main". Helper also checks. If CLI allows 100, it goes to helper which returns None. But CLI validation *must* reject it per contract text: "Validate ... value range ... in main").
    *   `VALUE = "99 "`: Trailing space? `parse()` might fail or succeed depending on implementation. Contract says "no whitespace". `strtol` stops at space. Rust `parse::<i32>()` requires the entire string to be consumed. `"99 "` fails parse. Prints `invalid`.
    *   `MODE = "0"`: Valid.
    *   `MODE = "1"`: Valid, triggers overflow path.

*   **Invariant:** The helper's behavior is pure and deterministic based on input bounds. The CLI layer acts as a strict filter mapping undefined/invalid states to the string `"overflow"` or `"invalid"`.
