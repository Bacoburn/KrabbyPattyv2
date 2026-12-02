## Rust interface

The crate root must export the following public items. No other public API is required for the CLI behavior, though `main` may be private or in `src/main.rs`.

```rust
pub enum Error {
    InvalidInput,
    Missing,
}

pub fn err_missing_lookup(value: i32, mode: u8) -> Result<i32, Error>
```

**Call sites and responsibilities:**
*   **`main` (CLI entry point):** Parses `argv[1]` and `argv[2]`, validates argument count (`argc != 3`), calls `err_missing_lookup`, and formats output.
*   **`err_missing_lookup`:** Contains all business logic: guard checks, mode branching, and result computation. This is the unit of verification for Kani.
*   **Parsing:** Handled in `main` using standard library methods (`str::parse`, bounds checking). No external parser crates.

## Observable behavior

**Input Consumption:**
*   The program reads exactly two command-line arguments (`argv[1]` and `argv[2]`).
*   `argv` length must be exactly 3. If `argc != 3`, output is `invalid\n`.
*   Arguments are parsed as base-10 integers with optional leading `+` or `-`. No whitespace allowed within the number. Trailing characters (other than `\0`) cause rejection.

**Parsing Validation:**
*   **Value (`argv[1]`):** Must be in range `-99..=99`.
*   **Mode (`argv[2]`):** Must be `0` or `1`.

**Output and Exit Status:**
*   **Success (Valid input, Mode 0):** Prints `<result>\n` to stdout. `result = value + 10`. Exit code 0.
*   **Missing (Valid input, Mode 1):** Prints `missing\n` to stdout. Exit code 0.
*   **Invalid Input (Malformed syntax or out-of-bounds):** Prints `invalid\n` to stdout. Exit code 0.
*   **Stderr:** Always empty.

**Edge Cases on Parsing:**
*   Empty string, non-digit characters (except leading `+`/`-`), overflow beyond `i32`, or partial matches are rejected.
*   Leading `+` is explicitly allowed by the C code (`*text != '+' ...`) and must be supported in Rust to match behavior exactly.

## Step-by-step implementation

1.  **Define `Error` Enum:**
    *   Create `pub enum Error { InvalidInput, Missing }`.
    *   Derive `Debug`, `PartialEq`, `Eq`.

2.  **Implement `err_missing_lookup`:**
    *   **Signature:** `pub fn err_missing_lookup(value: i32, mode: u8) -> Result<i32, Error>`
    *   **Guard Check:**
        *   If `mode` is not `0` and not `1`, return `Err(Error::InvalidInput)`.
        *   If `value < -99` or `value > 99`, return `Err(Error::InvalidInput)`.
    *   **Mode Branching:**
        *   If `mode == 0`:
            *   Compute `result = value + 10`.
            *   Since `value` is bounded `[-99, 99]`, `result` fits in `i32` without overflow.
            *   Return `Ok(result)`.
        *   If `mode == 1`:
            *   Return `Err(Error::Missing)`.
    *   *Note:* The contract specifies that Mode 1 results in a "missing" state, regardless of whether the value "exists". The C code simulates this via `lookup_score` returning -1 and `compute` returning default `0`. However, the contract explicitly overrides this behavior: "Mode 1 returns `Err(Error::Missing)`." We follow the contract's semantic repair.

3.  **Implement `main`:**
    *   Check `std::env::args().count() != 3`. If true, print `"invalid\n"` and exit with code 0.
    *   Retrieve arguments:
        ```rust
        let args: Vec<String> = std::env::args().collect();
        let val_str = &args[1];
        let mode_str = &args[2];
        ```
    *   **Parse Value:**
        *   Use `val_str.parse::<i32>()`.
        *   Check if the parsed value is within `-99..=99`.
        *   To replicate C's strict parsing (no trailing chars), verify that the entire string was consumed. Standard `parse::<i32>()` in Rust rejects invalid formats but might allow trailing whitespace if not careful? Actually, `str::parse` requires exact match for numeric types in many contexts, but to be safe and explicit like C's `strtol(..., &end, 10)` where `*end != '\0'`, we can verify the string representation matches or use a more robust check if needed. However, `i32::from_str` generally rejects trailing garbage. If `parse` fails OR range check fails, output `"invalid\n"`.
    *   **Parse Mode:**
        *   Use `mode_str.parse::<u8>()`.
        *   Check if parsed value is `0` or `1`. If not, output `"invalid\n"`.
        *   *Note:* C code rejects modes > 1. Rust `u8::from_str` will parse "2" as `2`. We must check `mode != 0 && mode != 1`.
    *   **Call Helper:**
        ```rust
        match err_missing_lookup(value, mode) {
            Ok(result) => println!("{}", result),
            Err(Error::InvalidInput) => println!("invalid"),
            Err(Error::Missing) => println!("missing"),
        }
        ```
    *   Exit with code 0.

## Rust ownership and safety decisions

*   **No Pointers/Borrows:** The C code uses pointers (`int *out`) for output parameters. In Rust, this is replaced by `Result<i32, Error>`. No manual memory management is required.
*   **Stack Allocation:** `value` and `mode` are small integers, living on the stack in C. In Rust, they are local variables in `main`.
*   **String Ownership:** `std::env::args()` returns owned `String`s. We can use `&str` slices via indexing or cloning if necessary, but keeping them as `String` or borrowing via `&args[i]` is safe and efficient.
*   **Overflow Safety:** The contract bounds `value` to `-99..=99`. Adding 10 results in a maximum of `109`, which fits comfortably in `i32`. No wrapping or overflow checks are needed for the arithmetic itself, but the input validation prevents out-of-range inputs.
*   **Signed Conversion:** The C code casts `long` (from `strtol`) to `int`. In Rust, `i32::from_str` handles this natively. We must ensure we parse into `i32` for value and `u8` for mode to match types.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0, Min Value:**
    *   Input: `-99 0`
    *   Expected Output: `-89\n`
    *   Branch: `mode == 0`, `value + 10`.
2.  **Valid Mode 0, Max Value:**
    *   Input: `99 0`
    *   Expected Output: `109\n`
    *   Branch: `mode == 0`, `value + 10`.
3.  **Valid Mode 0, Zero:**
    *   Input: `0 0`
    *   Expected Output: `10\n`
4.  **Valid Mode 1 (Missing):**
    *   Input: `50 1`
    *   Expected Output: `missing\n`
    *   Branch: `mode == 1`, returns `Err(Missing)`.
5.  **Invalid Mode:**
    *   Input: `50 2`
    *   Expected Output: `invalid\n`
    *   Reason: `mode` not in `[0, 1]`.
6.  **Value Out of Range (Low):**
    *   Input: `-100 0`
    *   Expected Output: `invalid\n`
7.  **Value Out of Range (High):**
    *   Input: `100 0`
    *   Expected Output: `invalid\n`
8.  **Malformed Input:**
    *   Input: `abc 0`
    *   Expected Output: `invalid\n`
9.  **Trailing Characters:**
    *   Input: `50a 0`
    *   Expected Output: `invalid\n` (C code checks `*end != '\0'`; Rust `parse` also rejects this).
10. **Wrong Argument Count:**
    *   Input: `50`
    *   Expected Output: `invalid\n`

**Verification Properties:**
*   The helper `err_missing_lookup` must behave correctly for all `i32` and `u8` inputs, including those that would be invalid in the CLI context (e.g., `value = 200`, `mode = 5`). These should return `Err(InvalidInput)`.
*   Mode 1 *always* returns `Err(Missing)` for valid inputs. It does not depend on `value`.
*   The CLI wrapper must strictly enforce the `-99..=99` and `0/1` bounds before calling the helper.
