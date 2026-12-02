## Rust interface

The crate must expose exactly one public function at the root level:

```rust
pub fn dangling_self_view(value: i32, mode: u8) -> Option<i32>
```

**Callers and Responsibilities:**
*   **`main`**: Reads two command-line arguments (`VALUE` and `MODE`). Parses them into `i32` and `u8`. Calls `dangling_self_view(value, mode)`. Prints the result or "invalid".
*   **`dangling_self_view` (Helper)**:
    *   **Validation**: Rejects `value` outside `-99..=99` and `mode` not in `{0, 1}` by returning `None`.
    *   **Computation**: For valid inputs, computes the result.
        *   Mode 0: Returns `Some(value - 4)`.
        *   Mode 1: The contract mandates a **repaired behavior** because the C source has undefined behavior (dangling pointer dereference). The safe Rust equivalent is to simply return `Some(value - 4)`, effectively ignoring the "self-referential" aspect which is invalid in safe Rust anyway.
    *   **Output**: Returns `Option<i32>`.

## Observable behavior

**Input Parsing (`main`):**
*   **Arguments**: Expects exactly 3 arguments (`argc == 3`). If not, print `invalid\n` and exit 0.
*   **Argument 1 (`VALUE`)**:
    *   Base-10 integer.
    *   Optional leading `+` or `-`.
    *   No whitespace allowed (implicit in `strtol` behavior if trailing chars are not `\0`).
    *   Valid range: `-99..=99`.
*   **Argument 2 (`MODE`)**:
    *   Base-10 integer.
    *   Optional leading `+` or `-`.
    *   Valid values: `0` or `1`.
*   **Invalidity**: If parsing fails (non-numeric, out of range, trailing characters), print `invalid\n` and exit 0.

**Computation & Output:**
*   **Success (Valid Input)**:
    *   Call `dangling_self_view(value, mode)`.
    *   If `Some(result)`, print `{result}\n`.
    *   If `None` (should theoretically not happen in CLI flow given validation, but good to handle), print `invalid\n`.
*   **Failure (Invalid Input)**:
    *   Print `invalid\n`.
*   **Exit Status**: Always `0`, regardless of success or failure.
*   **Stderr**: Empty in all paths.

**Repaired Behavior for Mode 1:**
*   C Source: `make_reading` returns a struct with an interior pointer to its own stack frame field `sample`. Dereferencing `result.view` is undefined behavior because the local variable dies upon return.
*   Contract Mandate: The Rust helper must behave as if it computed `value - 4` for both modes, avoiding any memory unsafety or dangling references.

## Step-by-step implementation

1.  **Implement `dangling_self_view`**:
    *   **Input**: `value: i32`, `mode: u8`.
    *   **Validation Check 1**: If `value < -99 || value > 99`, return `None`.
    *   **Validation Check 2**: If `mode != 0 && mode != 1`, return `None`.
    *   **Computation**:
        *   Calculate `diff = value - 4`. Note: Since `value` is in `-99..=99`, `diff` is in `-103..=95`. This fits safely in `i32` with no overflow risk.
        *   Return `Some(diff)`.
    *   *Note*: The contract specifies that the helper must handle the full domain check internally because Kani calls it directly with arbitrary values.

2.  **Implement `main`**:
    *   Import `std::env` and `std::process`.
    *   Get arguments via `env::args()`. Check length is exactly 3 (index 0 is program name, so slice `1..=2`). If not, print `"invalid"` and exit 0.
    *   **Parse First Argument (`value`)**:
        *   Use `i32::from_str_radix(arg1, 10)` or `parse::<i32>()`.
        *   Check if parsing succeeded. If not, print `"invalid"` and exit 0.
        *   Validate range: `if value < -99 || value > 99 { print "invalid"; exit 0 }`.
    *   **Parse Second Argument (`mode`)**:
        *   Use `u8::from_str_radix(arg2, 10)` or `parse::<u8>()`.
        *   Check if parsing succeeded. If not, print `"invalid"` and exit 0.
        *   Validate range: `if mode > 1 { print "invalid"; exit 0 }`. (Since `u8`, it cannot be negative, so just check `> 1`).
    *   **Call Helper**:
        *   `let result = dangling_self_view(value, mode);`
    *   **Output**:
        *   If `result.is_some()`, print `{result.unwrap()}\n`.
        *   Else (should not happen after validation), print `"invalid\n"`.
    *   Exit 0.

3.  **CLI Contract Specifics**:
    *   Use `std::fmt::Write` or `println!` for output.
    *   Ensure `stderr` is never written to.
    *   Ensure exit code is explicitly 0 (`process::exit(0)`).

## Rust ownership and safety decisions

*   **Memory Safety**: The C code involves a struct `reading` that holds a pointer to its own stack-allocated field `sample`. When returned, this becomes a dangling pointer. Safe Rust cannot represent this directly without unsafe blocks.
*   **Repaired Behavior**: The contract explicitly asks for a "repaired result" for mode 1. This means we do *not* attempt to simulate the dangling pointer semantics (which are undefined). Instead, we model the *logical intent* of the computation which is `value - 4`.
*   **Data Types**:
    *   `value`: `i32`. Range `-99..=99`.
    *   `mode`: `u8`. Valid values `0, 1`.
    *   Return: `Option<i32>`.
*   **No Unsafe Code Required**: Because the contract mandates a safe interpretation of the undefined behavior, no `unsafe` blocks are needed in the translation. The "dangling" aspect is neutralized by returning the calculated integer value directly rather than referencing any local struct data.
*   **Allocation**: None required for the core logic. String allocations only for CLI parsing intermediates if using `.to_string()`, but `parse()` borrows strings efficiently.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0 (Defined Path)**:
    *   Input: `50 0`
    *   Expected Output: `46\n` (50 - 4)
    *   Branch: `mode == 0` -> `Some(value - 4)`

2.  **Valid Mode 1 (Repaired Undefined Path)**:
    *   Input: `50 1`
    *   Expected Output: `46\n`
    *   Reason: Contract repairs the UB by returning `value - 4`.
    *   Branch: `mode == 1` -> `Some(value - 4)`

3.  **Lower Bound Value**:
    *   Input: `-99 0`
    *   Expected Output: `-103\n`
    *   Invariant: No overflow in `i32`.

4.  **Upper Bound Value**:
    *   Input: `99 1`
    *   Expected Output: `95\n`
    *   Invariant: No overflow in `i32`.

5.  **Out of Range Value (Low)**:
    *   Input: `-100 0`
    *   Expected Output: `invalid\n`
    *   Validation: `value < -99` check fails.

6.  **Out of Range Value (High)**:
    *   Input: `100 0`
    *   Expected Output: `invalid\n`
    *   Validation: `value > 99` check fails.

7.  **Invalid Mode**:
    *   Input: `50 2`
    *   Expected Output: `invalid\n`
    *   Validation: `mode != 0 && mode != 1` check fails.

8.  **Negative Mode (if parsed as signed then cast, but CLI parses as u8)**:
    *   Input: `50 -1`
    *   Behavior: `parse::<u8>()` will fail because `-1` is not a valid unsigned decimal representation in standard parsing unless explicitly handled. However, the C code uses `strtol` which allows negative signs but checks bounds. In Rust, `parse::<u8>("-1")` returns an error.
    *   Expected Output: `invalid\n`

9.  **Non-numeric Input**:
    *   Input: `abc 0`
    *   Expected Output: `invalid\n`

10. **Trailing Whitespace/Chars**:
    *   Input: `50 0x1`
    *   C Behavior: `strtol` stops at `x`, returns 0 for mode, `end != text`? No, `end` points to `x`. `*end != '\0'` is true. Returns 0 (failure).
    *   Rust Behavior: `parse::<u8>("0x1")` fails.
    *   Expected Output: `invalid\n`

**Verification Properties:**
*   The helper `dangling_self_view` must return `None` for any `value` outside `-99..=99` or `mode` outside `{0,1}`.
*   For valid inputs, the output of `main` must match `value - 4` followed by a newline.
*   No data races or unsafe memory accesses occur.
