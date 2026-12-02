## Rust interface

The crate must expose the following public function at its root (e.g., `src/lib.rs`):

```rust
pub fn uaf_destroy_tree(value: i32, mode: u8) -> Option<i32>
```

**Calling Context:**
*   `main` in `src/main.rs` must call `uaf_destroy_tree`.
*   **Parsing**: CLI argument parsing (base-10 integers with optional sign, range checks) belongs in `main`.
*   **Validation**: Rejection of values outside `-99..=99` and modes not in `{0, 1}` returns `None` inside the helper.
*   **Computation**: The core logic (calculating `value - 7`) is inside `uaf_destroy_tree`.
*   **Synchronization/Concurrency**: None required. This is a single-threaded simulation of memory ownership semantics using safe Rust constructs.
*   **Output**: `main` prints the result or "invalid" followed by a newline to stdout.

## Observable behavior

**Input Consumption:**
*   The program expects exactly two command-line arguments: `VALUE` and `MODE`.
*   `VALUE`: Base-10 signed integer, optional leading `+` or `-`, no whitespace. Range for CLI acceptance is `-99..=99`.
*   `MODE`: Base-10 unsigned integer (implicitly non-negative due to parse logic), optional leading `+`. Must be `0` or `1` for valid computation.
*   If `argc != 3`, or if either argument fails parsing (invalid characters, trailing characters out of range, or value out of bounds), the program prints `invalid\n` to stdout and exits with status `0`.

**Computation Logic:**
*   **Mode 0**: Returns `Some(value - 7)`. This simulates reading data before freeing the parent.
*   **Mode 1 (Repaired Behavior)**: The C code has undefined behavior (UAF). The contract mandates a repaired result: return `Some(value - 7)` by ensuring the child's value is copied *before* the "parent" is dropped or replaced with safe ownership transfer. In safe Rust, this means we do not attempt to access freed memory; we simply return the computed value directly as if it were safely cloned.
*   **Rejection**: If `value` is outside `-99..=99` or `mode` is not `0` or `1`, `uaf_destroy_tree` returns `None`. The CLI detects this and prints `invalid\n`.

**Output:**
*   **Success**: Prints the integer result (e.g., `42 - 7 = 35`) followed by a newline to stdout. Exit status `0`.
*   **Failure/Invalid Input**: Prints `invalid` followed by a newline to stdout. Exit status `0`.
*   **Stderr**: Empty on all paths.

## Step-by-step implementation

1.  **Define the Helper Function (`uaf_destroy_tree`)**:
    *   Accept `value: i32` and `mode: u8`.
    *   **Validation Step**: Check if `value < -99 || value > 99`. If true, return `None`.
    *   **Validation Step**: Check if `mode != 0 && mode != 1`. If true, return `None`.
    *   **Computation**: Calculate `result = value.checked_sub(7)`.
        *   Note: Since `value` is in `-99..=99`, `value - 7` will be in `-106..=92`. This fits in `i32` without overflow. However, using `checked_sub` is safer practice. If it returns `None` (impossible here given bounds), return `None`.
    *   **Mode Handling**:
        *   The contract requires simulating the "copy before drop" or "ownership transfer" to avoid UAF. In Rust, we don't have manual memory management.
        *   For **Mode 0**: The C code reads `*view` after no destruction yet (conceptually). We just return `Some(result)`.
        *   For **Mode 1**: The C code destroys the parent and then reads from a dangling pointer. The contract mandates returning the *repaired* result. This implies we must effectively "save" the value before any potential invalidation logic would occur in C. In Rust, we simply return `Some(result)`.
    *   **Return**: Return `Some(result)` if valid, `None` if validation failed earlier.

    *Pseudocode for helper:*
    ```rust
    pub fn uaf_destroy_tree(value: i32, mode: u8) -> Option<i32> {
        // 1. Value Bounds Check
        if value < -99 || value > 99 {
            return None;
        }
        // 2. Mode Check
        if mode != 0 && mode != 1 {
            return None;
        }

        // 3. Computation (Safe in Rust)
        // In C Mode 1, UAF occurs here. We simulate the "repaired" behavior
        // by ensuring we hold the value safely before any hypothetical deallocation.
        let result = value.checked_sub(7).unwrap(); // Safe due to bounds check above

        // The contract says: "Copy the child's scalar result while the parent still owns it
        // or take ownership of the child before dropping the parent."
        // In Rust, we just return the value. The "view" is just an i32.
        Some(result)
    }
    ```

2.  **Implement `main`**:
    *   Access `std::env::args()`.
    *   Check if arguments count is exactly 3. If not, print `invalid\n` and exit 0.
    *   Parse `argv[1]` as `i32`:
        *   Use `.parse::<i32>()`.
        *   Handle `ParseIntError` -> print `invalid\n` and exit 0.
    *   Parse `argv[2]` as `u8`:
        *   Use `.parse::<u8>()`.
        *   Handle `ParseIntError` -> print `invalid\n` and exit 0.
    *   Call `uaf_destroy_tree(value, mode)`.
    *   If `Some(res)`, print `"{res}\n"`.
    *   If `None`, print `"invalid\n"`.
    *   Exit with status `0`.

3.  **CLI Parsing Details**:
    *   The C `parse_arg` allows leading `+` or `-`. Rust's `i32::from_str` and `u8::from_str` natively handle these.
    *   The C check ensures no trailing characters (`*end != '\0'`). Rust's `.parse()` also requires the entire string to be consumed for integer parsing (it fails if there are trailing non-digit characters like 'a').
    *   Range checks are handled in the helper, but the contract says "reject values outside `-99..=99`... with `None`". The CLI should print `invalid` for `None`.

## Rust ownership and safety decisions

*   **Memory Management**: The C code uses `malloc`/`free`. Rust uses RAII. We do not need `Box` or `RawPtr` because the "tree" consists only of an integer value (`int`) in this simplified model. If we were strictly simulating pointers, we would use `Box::new`, but since the output is just an `i32`, standard primitives are sufficient and safer.
*   **UAF Simulation**: The contract asks to expose the *repaired* behavior. In safe Rust, UAF is impossible. We model the "safe" path: calculate the value, ensure it's valid, return it. For Mode 1, instead of accessing freed memory (which would be a panic or UB in C), we rely on the fact that `value` is passed by value and `result` is computed from it before any drop logic (which doesn't exist for `i32`).
*   **Type Safety**:
    *   `value: i32`: Handles signed integers.
    *   `mode: u8`: Handles 0 and 1.
    *   `Option<i32>`: Distinguishes between valid computation results (`Some`) and invalid inputs/failures (`None`).
*   **Bounds Checking**: The contract requires rejecting values outside `-99..=99` inside the helper. This ensures that even if `main` passes a wider range (as Kani might), the helper enforces the CLI-compatible boundary for valid outputs.

## Boundary cases and verification

1.  **Valid Mode 0**:
    *   Input: `10 0`
    *   Helper: `value=10, mode=0`. Valid. `result = 3`. Returns `Some(3)`.
    *   Output: `3\n`.
2.  **Valid Mode 1 (Repaired)**:
    *   Input: `10 1`
    *   Helper: `value=10, mode=1`. Valid. `result = 3`. Returns `Some(3)`.
    *   Output: `3\n`.
    *   *Verification*: Ensures the "repaired" behavior returns the same result as Mode 0 for valid inputs.
3.  **Edge Value -99**:
    *   Input: `-99 0`
    *   Helper: `value=-99, mode=0`. Valid. `result = -106`. Returns `Some(-106)`.
    *   Output: `-106\n`.
4.  **Edge Value 99**:
    *   Input: `99 1`
    *   Helper: `value=99, mode=1`. Valid. `result = 92`. Returns `Some(92)`.
    *   Output: `92\n`.
5.  **Out of Range Value**:
    *   Input: `100 0`
    *   Helper: `value=100`. Rejects. Returns `None`.
    *   CLI: Prints `invalid\n`.
6.  **Invalid Mode**:
    *   Input: `10 2`
    *   Helper: `mode=2`. Rejects. Returns `None`.
    *   CLI: Prints `invalid\n`.
7.  **Missing Arguments**:
    *   Input: `10`
    *   CLI: `argc != 3`. Prints `invalid\n`.
8.  **Invalid String Format**:
    *   Input: `abc 0`
    *   CLI: Parse fails. Prints `invalid\n`.
9.  **Trailing Characters**:
    *   Input: `10x 0`
    *   CLI: `u32::from_str("10x")` fails. Prints `invalid\n`.
10. **Negative Mode (if parseable)**:
    *   Input: `10 -1`
    *   CLI: `u8::from_str("-1")` fails (overflow/negative). Prints `invalid\n`.
