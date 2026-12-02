## Rust interface

**Public Helper** (must be exposed at crate root):
```rust
pub fn oob_negative_offset(value: i32, mode: u8) -> Option<i32>
```

**Main Function**:
A standard `fn main()` that parses CLI arguments and calls `oob_negative_offset`.

**Responsibility Mapping**:
1.  **Parsing**: `main` handles `std::env::args` parsing, validation of ranges `-99..=99` for value and `0..=1` for mode.
2.  **Validation & Computation**: `oob_negative_offset` checks domain validity (though contract says check inside helper, the C source validates in main; Rust must ensure no UB occurs regardless). Specifically:
    *   Reject `value` outside `-99..=99` -> `None`.
    *   Reject `mode` not `0` or `1` -> `None`.
3.  **Output**: `main` prints the result to stdout (integer + newline) or "invalid" + newline on failure.

## Observable behavior

**Input Consumption**:
*   Reads exactly two command-line arguments from `std::env::args()`.
*   Arguments are base-10 integers with optional leading `+` or `-`.
*   No whitespace allowed within the number string.
*   If `argc != 3`, or parsing fails, or values are out of bounds (`-99..=99` for value, `0..1` for mode), the program prints `invalid\n` and exits with status `0`.

**Processing Logic**:
*   **Mode 0**: Computes `value + 2`. The C code simulates an OOB read by accessing index `-1` of a small array. The Rust contract explicitly defines this path to return `Some(value + 2)`. This avoids the undefined behavior of negative indexing in C while satisfying the test expectation for "defined demo path".
*   **Mode 1**: The C code reads index `-1` (UB). The contract requires returning `None` for Mode 1.

**Output Specifications**:
*   **Success (Value computed)**: Prints the integer result followed by a newline (`\n`). Exit status `0`.
*   **Failure (Invalid args or None result)**: Prints `invalid\n`. Exit status `0`.
*   **Stderr**: Must be empty for all paths.

**Exit Statuses**:
*   Always `0` according to the contract ("All these paths use exit status 0").

## Step-by-step implementation

1.  **Implement `oob_negative_offset(value: i32, mode: u8) -> Option<i32>`**:
    *   **Validation**:
        *   If `mode != 0` and `mode != 1`, return `None`.
        *   If `value < -99` or `value > 99`, return `None`.
    *   **Computation**:
        *   If `mode == 0`:
            *   Compute `result = value + 2`.
            *   Return `Some(result)`.
        *   If `mode == 1`:
            *   Return `None` (repairs the UB defined in C).

2.  **Implement `main`**:
    *   Get arguments via `std::env::args()`.
    *   Check if arguments count is exactly 3 (program name + 2 args). If not, print `invalid\n` and exit 0.
    *   Parse the first argument (`argv[1]`) into an `i32` named `value`.
        *   Use `.parse::<i32>().ok()`.
        *   Validate range: `-99..=99`. If out of bounds or parsing failed, print `invalid\n` and exit 0.
    *   Parse the second argument (`argv[2]`) into a `u8` named `mode`.
        *   Use `.parse::<u8>().ok()`.
        *   Validate range: `0..=1`. If out of bounds or parsing failed, print `invalid\n` and exit 0.
    *   Call `oob_negative_offset(value, mode)`.
    *   Handle result:
        *   If `Some(val)`: Print `"{val}\n"`.
        *   If `None`: Print `"invalid\n"`.
    *   Exit with status `0`.

## Rust ownership and safety decisions

**Pointer/Index Handling**:
*   The C code uses a negative index `previous = -1` into a stack array. In Rust, this is impossible to replicate safely via standard indexing.
*   **Decision**: Do not attempt to simulate the OOB access. The contract explicitly states "Mode 1 returns `None`" and "Mode 0 returns `Some(value + 2)`". We implement the *semantic* result of the defined path and a safe rejection of the undefined path.

**Type Conversion**:
*   The C code uses `long` for `strtol`. Rust `i32::parse` handles sign and base-10 directly.
*   Range checks in C (`value < minimum || value > maximum`) are handled explicitly in Rust after parsing to avoid panic on `u8` out-of-bounds if we were to parse into `u8` first, but since we parse `u8` then check `0..=1`, or parse `i32` then check `-99..=99`, it is safe.

**Memory/Allocation**:
*   No heap allocations required. Stack-based integers suffice.

**Traits**:
*   `std::fmt::Display` (for printing).
*   `std::str::FromStr` (via `.parse()`).

## Boundary cases and verification

**Test Cases**:

1.  **Valid Mode 0, Positive Value**:
    *   Input: `50 0`
    *   Logic: `value=50`, `mode=0`. Returns `Some(52)`.
    *   Output: `52\n`

2.  **Valid Mode 0, Negative Value**:
    *   Input: `-50 0`
    *   Logic: `value=-50`, `mode=0`. Returns `Some(-48)`.
    *   Output: `-48\n`

3.  **Valid Mode 0, Boundary Values**:
    *   Input: `-99 0` -> `Some(-97)`
    *   Input: `99 0` -> `Some(101)`
    *   Output: `-97\n`, `101\n` respectively.

4.  **Mode 1 (UB Repair)**:
    *   Input: `50 1`
    *   Logic: Mode is invalid per contract repair. Returns `None`.
    *   Output: `invalid\n`

5.  **Invalid Value Range**:
    *   Input: `100 0` -> Fails range check `-99..=99`.
    *   Output: `invalid\n`
    *   Input: `-100 0` -> Fails range check.
    *   Output: `invalid\n`

6.  **Invalid Mode**:
    *   Input: `50 2` -> Fails mode check `0 or 1`.
    *   Output: `invalid\n`
    *   Input: `50 -1` -> Parse error for u8 (unsigned).
    *   Output: `invalid\n`

7.  **Parsing Errors**:
    *   Input: `abc 0` -> Parse error.
    *   Output: `invalid\n`
    *   Input: `50 xyz` -> Parse error.
    *   Output: `invalid\n`

8.  **Missing/Extra Arguments**:
    *   Input: `50` -> Arg count != 3.
    *   Output: `invalid\n`
    *   Input: `50 0 extra` -> Arg count != 3.
    *   Output: `invalid\n`

9.  **Verifier Direct Calls to Helper**:
    *   `oob_negative_offset(100, 0)` -> Returns `None` (value out of bounds).
    *   `oob_negative_offset(50, 2)` -> Returns `None` (mode out of bounds).
    *   `oob_negative_offset(-99, 0)` -> Returns `Some(-97)`.
