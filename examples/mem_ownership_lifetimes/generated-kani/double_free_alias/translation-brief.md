## Rust interface

The program exposes a single public entry point from the root module (`lib.rs` or `main.rs`):

```rust
pub fn double_free_alias(value: i32, mode: u8) -> Option<i32>
```

**Caller Responsibilities:**
1.  **Input Parsing**: In `main`, parse exactly two command-line arguments (`argv[1]`, `argv[2]`) as base-10 integers.
2.  **Validation**: Pass the parsed values to `double_free_alias`. If parsing fails (non-numeric, out of range for mode not in `[0, 1]`), print `"invalid"` and exit 0.
3.  **Output**: If `double_free_alias` returns `Some(result)`, print the result followed by a newline. If `None`, print `"invalid"`.
4.  **Exit Status**: Always exit with status code `0`.

## Observable behavior

**Input Handling:**
*   Read exactly two arguments from `std::env::args()`.
*   Argument 1 (`VALUE`): Must be a valid signed integer in range `[-99, 99]`. Strict parsing: no whitespace, optional leading `+` or `-`, digits only.
*   Argument 2 (`MODE`): Must be a valid unsigned integer in range `[0, 1]`. Same strict parsing rules.
*   If `argc != 3`, or if either argument fails parsing/range checks, output `invalid\n` to stdout.

**Computation:**
*   **Mode 0**: Returns `value + 10`. Simulates a single release of an allocation.
*   **Mode 1**: C source has undefined behavior (double free). The Rust contract repairs this by returning `value + 10` (same as mode 0) but implemented safely (single ownership/release).

**Output & Exit:**
*   Success (`Some(i32)`): Print the integer value followed by `\n`.
*   Invalid Input/Result (`None` or `invalid` args): Print `invalid\n`.
*   **Stderr**: Never written to. Always empty.
*   **Exit Code**: Always `0` (success).

**Limits:**
*   Value range: `-99` to `99`.
*   Mode range: `0` to `1`.
*   Computation result: No overflow because max value is `99 + 10 = 109`, which fits easily in `i32`. Min value `-99 + 10 = -89`.

## Step-by-step implementation

1.  **Parse Arguments**:
    *   Get iterator from `std::env::args()`.
    *   Check length is exactly 3 (program name + 2 args). If not, print `"invalid"` and exit(0).
    *   Extract `arg1` (value) and `arg2` (mode) as `&str`.

2.  **Parse Value**:
    *   Try `i32::from_str_radix(arg1, 10)`.
    *   Check if result is `Ok(v)` and `-99 <= v <= 99`.
    *   If not, print `"invalid"` and exit(0).

3.  **Parse Mode**:
    *   Try `u8::from_str_radix(arg2, 10)`.
    *   Check if result is `Ok(m)` and `m <= 1` (since mode is u8, min is 0).
    *   If not, print `"invalid"` and exit(0).

4.  **Call Core Logic**:
    *   Call `double_free_alias(v, m)`.

5.  **Handle Result**:
    *   If `Some(res)`, print `{res}\n`.
    *   If `None`, print `"invalid\n"`.

6.  **Implementation of `double_free_alias`**:
    *   Check if `mode == 0` or `mode == 1`. If not (handled by caller, but good for defensive coding), return `None`.
    *   Check if `value` is in `[-99, 99]`. If not, return `None`.
    *   **Mode 0 Logic**:
        *   Allocate memory on heap: `let box_val = Box::new(value + 10);`
        *   Create an alias reference (safe borrow): `let alias_ref: &i32 = &box_val;`
        *   Read result: `let result = *alias_ref;`
        *   Release allocation: `drop(box_val);` // Explicit drop to show release, or let it fall out of scope.
        *   Return `Some(result)`.
    *   **Mode 1 Logic (Repaired)**:
        *   The C source double-frees. The Rust contract requires a "repaired" version that avoids UB.
        *   Since we cannot duplicate ownership, we simulate the *logical* outcome of the defined path (mode 0) while maintaining safety.
        *   Allocate: `let box_val = Box::new(value + 10);`
        *   Read result: `let result = *box_val;`
        *   Release allocation: `drop(box_val);`
        *   Return `Some(result)`.
        *   *Note*: The prompt says "Use the result above for the repaired Rust mode." implying Mode 1 returns `value + 10` just like Mode 0, but implemented without UB.

## Rust ownership and safety decisions

*   **Allocation**: Use `Box<T>` or `std::alloc::alloc` if low-level simulation is strictly required. However, `Box` is the standard safe abstraction for "heap allocation" in high-level Rust. Given the prompt's focus on "release," using `Box` makes the ownership clear.
*   **Alias Simulation**: In C, `alias = owner;` creates a pointer to the same memory. In Rust, this corresponds to creating a reference `&T`. References are borrowed, not owned.
    *   `let alias_ref: &i32 = &box_val;` borrows from `box_val`.
    *   This is safe because `box_val` remains alive (in scope) until it is dropped.
*   **Release**:
    *   In C Mode 0: `free(owner)` is called once. The pointer `alias` still points to freed memory (dangling), but is not used for write or further free in this path.
    *   In Rust: `drop(box_val)` frees the heap memory. The reference `alias_ref` becomes invalid after `drop`. However, we read `result = *alias_ref` *before* dropping, which is safe.
    *   In C Mode 1: `free(alias)` causes double free UB.
    *   In Rust Repaired Mode 1: We only call `drop(box_val)` once. We do not have a second "owner" to drop. The "repair" is simply ensuring single ownership/release, returning the computed value `value + 10`.
*   **Type Safety**:
    *   `value` is `i32`.
    *   `mode` is `u8`.
    *   Return type `Option<i32>` handles invalid inputs or modes not in `[0,1]`.
*   **Bounds/Conversions**:
    *   The validation `-99 <= value <= 99` prevents overflow during `value + 10`.
    *   Parsing uses `i32::from_str_radix` and `u8::from_str_radix` which check for out-of-range values natively.

## Boundary cases and verification

**Test Cases:**

1.  **Valid Mode 0**:
    *   Input: `10 0`
    *   Expected Output: `20`
    *   Branch: Computes `10 + 10`, allocates, borrows, drops, returns `Some(20)`.

2.  **Valid Mode 1 (Repaired)**:
    *   Input: `50 1`
    *   Expected Output: `60`
    *   Branch: Computes `50 + 10`, allocates, reads, drops, returns `Some(60)`. No double free.

3.  **Min Value**:
    *   Input: `-99 0`
    *   Expected Output: `-89`

4.  **Max Value**:
    *   Input: `99 1`
    *   Expected Output: `109`

5.  **Invalid Mode (Out of Range)**:
    *   Input: `10 2`
    *   Expected Output: `invalid`
    *   Reason: Mode parsing fails or check `mode <= 1` fails.

6.  **Invalid Value (Out of Range)**:
    *   Input: `100 0`
    *   Expected Output: `invalid`
    *   Reason: Value parsing fails or check `value <= 99` fails.

7.  **Missing Arguments**:
    *   Input: `10`
    *   Expected Output: `invalid`
    *   Reason: `argc != 3`.

8.  **Non-numeric Input**:
    *   Input: `abc 0`
    *   Expected Output: `invalid`
    *   Reason: Parsing fails.

9.  **Empty String Argument**:
    *   Input: `" 0"` (space in value) or `"" "0"`
    *   Expected Output: `invalid`
    *   Reason: Parsing fails (`from_str_radix` on invalid chars).

10. **Sign Handling**:
    *   Input: `+50 0`
    *   Expected Output: `60` (if parser supports `+`, which `i32::from_str_radix` does not by default for leading `+` in all contexts? Actually `strtol` in C handles it. Rust's `parse()` handles `+`. `from_str_radix` might be stricter. To match C's `strtol` behavior exactly, we should use `s.parse::<i32>()` which allows optional sign, or implement manual parsing if strict radix is needed. The contract says "base-10 integer with an optional leading sign". `i32::from_str_radix(s, 10)` does *not* allow leading `+`. The C code uses `strtol`. To be safe and match the "optional leading sign" requirement explicitly mentioned in the prompt's analysis of C behavior (`parse_arg` checks `*text != '+' && ...`), we should use standard parsing that handles signs, or manually strip it. However, `i32::from_str_radix` is stricter. Let's look at the C code: `strtol` handles signs. The Rust equivalent that mimics `strtol`'s sign handling for base 10 is `s.parse::<i32>()`.
    *   Correction: Use `arg1.parse::<i32>().ok()?` to handle optional `+/-`. Then check range.

**Refined Parsing Step**:
1.  Parse value using `arg1.parse::<i32>()`. Check for error.
2.  Check `-99 <= v && v <= 99`.
3.  Parse mode using `arg2.parse::<u8>().ok()?` (Note: u8 parse doesn't take signs, but C mode args are `0` or `1`. If input is `+0`, `strtol` returns 0. Rust's `parse::<u8>` fails on `+0`. The C code `parse_arg` checks for sign *before* calling `strtol`. So `+0` is valid in C. To match C exactly, we should allow optional sign in mode parsing too.
    *   C Logic: `strtol(..., 10)`.
    *   Rust Equivalent: Parse as `i32` first, then cast to `u8`, checking range. Or use a custom parser. Given the simplicity, parsing as `i32` and casting is safer for sign handling.
    *   Let's adjust: Parse mode argument as `i32`. Check it is 0 or 1. Then cast to `u8`.

**Revised Step 3 (Parse Mode)**:
*   Try `let m_i32: i32 = arg2.parse().map_err(|_| "invalid")?;`
*   If `m_i32 < 0 || m_i32 > 1`, return invalid.
*   `let mode = m_i32 as u8;`

This ensures `+1` and `-0` (though -0 is 0) are handled consistently with C's `strtol`.
