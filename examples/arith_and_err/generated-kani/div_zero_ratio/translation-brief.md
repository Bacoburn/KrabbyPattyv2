## Rust interface

**Public Helper:**
```rust
pub fn div_zero_ratio(value: i32, mode: u8) -> Option<i32>
```
*   **Role:** Core logic. Handles validation, computation, and safe division.
*   **Usage:** Called by `main` after parsing CLI args. Also called directly by Kani/verifiers.

**Main Function:**
```rust
fn main()
```
*   **Role:** CLI entry point.
*   **Responsibilities:**
    1.  Parse exactly two arguments from `argv`.
    2.  Validate range (`-99..=99` for value, `0..=1` for mode).
    3.  Call `div_zero_ratio`.
    4.  Print specific strings to `stdout` based on result.

**Where parsing belongs:** In `main`, using `std::env::args` or `std::process::args_os` converted to strings. Do **not** put CLI parsing logic inside `div_zero_ratio`.

## Observable behavior

**Input Consumption:**
*   Read from command-line arguments (`argv[1]`, `argv[2]`).
*   **Format:** Base-10 integer strings. Optional leading `+` or `-`. No whitespace inside the number.
*   **Validation Limits:**
    *   `value`: Must be in `[-99, 99]`.
    *   `mode`: Must be `0` or `1`.
*   **EOF/Termination:** Not applicable for CLI args; handled by `argc` check.

**Output & Status:**
*   **Success (Valid pair):**
    *   If `div_zero_ratio` returns `Some(v)`: Print `v` followed by `\n`.
    *   Exit status: `0`.
    *   Stderr: Empty.
*   **Helper Returns `None` (Valid input, logical error):**
    *   Mode 1 always triggers this.
    *   Print `division error\n`.
    *   Exit status: `0`.
    *   Stderr: Empty.
*   **Invalid Input:**
    *   Wrong argument count (`argc != 3`).
    *   Non-numeric characters, overflow, or out-of-range values for either arg.
    *   Print `invalid\n`.
    *   Exit status: `0`.
    *   Stderr: Empty.

**Repair of Undefined Behavior:**
*   C Mode 1 divides by `0` (UB).
*   Rust explicitly returns `None` for Mode 1, printing `division error`. This is the defined repair contract.

## Step-by-step implementation

1.  **Implement `div_zero_ratio`:**
    *   **Input:** `value: i32`, `mode: u8`.
    *   **Guard Check:**
        *   If `value < -99` or `value > 99`, return `None`.
        *   If `mode != 0` and `mode != 1`, return `None`.
    *   **Computation (Mode 0):**
        *   Divisor is constant `4`.
        *   Use `value.checked_div(4)`.
        *   Return the result of `checked_div`. Note: `i32::checked_div` returns `None` if divisor is zero. Here divisor is `4`, so it won't be `None` due to division by zero, but we use `checked_div` as per contract requirement to "represent a zero divisor as None" (conceptually aligning with safety patterns, even though `4` is safe). *Correction*: The contract says "Use `checked_div` to represent a zero divisor as `None`." Since Mode 0 uses divisor `4`, `checked_div(4)` will succeed. We must return the `Option<i32>` directly from `checked_div`.
    *   **Computation (Mode 1):**
        *   Return `None` immediately (as per contract: "Mode 1 returns None").

2.  **Implement `main`:**
    *   Get arguments via `std::env::args()`.
    *   Check if `args.count() != 3` (iterating or collecting to vector/list). If so, print `invalid\n` and exit(0).
    *   Extract `arg1` (index 1) and `arg2` (index 2).
    *   **Parse Value:**
        *   Attempt to parse `arg1` as `i32`.
        *   Use `arg1.parse::<i32>()`.
        *   Check if result is `Ok(v)` AND `-99 <= v <= 99`.
        *   If fail, print `invalid\n`, exit(0).
    *   **Parse Mode:**
        *   Attempt to parse `arg2` as `u8`.
        *   Use `arg2.parse::<u8>()`.
        *   Check if result is `Ok(m)` AND `(m == 0 || m == 1)`.
        *   If fail, print `invalid\n`, exit(0).
    *   **Compute:**
        *   Call `let result = div_zero_ratio(value, mode);`
    *   **Output:**
        *   Match `result`:
            *   `Some(val)` -> `println!("{}", val);`
            *   `None` -> `println!("division error");`
    *   Exit(0).

## Rust ownership and safety decisions

**Parsing & Conversion:**
*   Use `std::str::FromStr` (`parse()`) for robust integer parsing. It handles signs, digits, and overflow automatically, returning a `Result`. This replaces the manual pointer walking and `strtol` in C.
*   The contract requires specific range checks (`-99..=99`). Rust's `i32::from_str` can parse numbers wider than 99 but within `i32` range. We must add explicit bounds checks after parsing: `if value < -99 || value > 99 { return None/invalid }`.

**Signed Conversion:**
*   `mode` is `u8` in Rust signature. CLI parsing of `0` or `1` fits in `u8`. No negative modes are allowed by contract (`parse_arg` in C accepted 0-1). The helper accepts `u8`.

**Safety Types:**
*   `Option<i32>`: Represents the presence or absence of a valid result.
*   `i32::checked_div(n)`: Returns `None` if division by zero occurs. While Mode 0 uses divisor `4`, using `checked_div` is mandated by contract to demonstrate safe division patterns.

**State & Lifetimes:**
*   No long-lived state. All data is stack-local within `main` or passed directly to `div_zero_ratio`.
*   Strings from `args` are borrowed via `&str` in `parse()`.

## Boundary cases and verification

**Representative Inputs:**

1.  **Normal Case:** `50 0`
    *   Parse: `value=50`, `mode=0`.
    *   Helper: `50.checked_div(4)` -> `Some(12)`.
    *   Output: `12\n`.
    *   Branch: Mode 0, valid range.

2.  **Normal Case (Negative):** `-99 0`
    *   Parse: `value=-99`, `mode=0`.
    *   Helper: `-99.checked_div(4)` -> `Some(-24)`.
    *   Output: `-24\n`.
    *   Branch: Lower bound of value.

3.  **Boundary Value:** `99 0`
    *   Parse: `value=99`, `mode=0`.
    *   Helper: `99.checked_div(4)` -> `Some(24)`.
    *   Output: `24\n`.
    *   Branch: Upper bound of value.

4.  **UB Repair (Mode 1):** `50 1`
    *   Parse: `value=50`, `mode=1`.
    *   Helper: Returns `None` explicitly.
    *   Output: `division error\n`.
    *   Branch: Mode 1 check.

5.  **Out of Range Value:** `100 0`
    *   Parse: Fails range check `-99..=99`.
    *   Output: `invalid\n`.
    *   Branch: Value limit > 99.

6.  **Out of Range Value (Negative):** `-100 0`
    *   Parse: Fails range check.
    *   Output: `invalid\n`.
    *   Branch: Value limit < -99.

7.  **Invalid Mode:** `50 2`
    *   Parse: Fails mode check (`!= 0 && != 1`).
    *   Output: `invalid\n`.
    *   Branch: Mode limit.

8.  **Overflow in Parse:** `999999999999 0`
    *   Parse: `i32::from_str` fails/returns Err or value outside range.
    *   Output: `invalid\n`.
    *   Branch: Overflow or Range check.

9.  **Non-numeric:** `abc 0`
    *   Parse: `Err`.
    *   Output: `invalid\n`.
    *   Branch: Syntax error.

10. **Missing Args:** `50`
    *   Arg count != 3.
    *   Output: `invalid\n`.

11. **Extra Args:** `50 0 99`
    *   Arg count != 3.
    *   Output: `invalid\n`.

**Verifier Checks:**
*   Ensure `div_zero_ratio` returns `None` for any `mode != 0/1`.
*   Ensure `div_zero_ratio` returns `None` for any `value < -99` or `> 99`.
*   Ensure `div_zero_ratio(value, 0)` is mathematically equivalent to integer division by 4.
