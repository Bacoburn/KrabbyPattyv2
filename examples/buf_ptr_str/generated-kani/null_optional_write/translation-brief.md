## Rust interface

**Public API:**
```rust
pub fn null_optional_write(value: i32, mode: u8) -> Option<i32>
```

**Callers:**
- `main` (or entry point) must parse CLI arguments and call `null_optional_write`.
- The verifier (Kani) calls `null_optional_write` directly with full domain values.

**Responsibility Allocation:**
- **Parsing**: In `main`, using `std::str::FromStr` or manual parsing, validating range `[-99, 99]` for value and `[0, 1]` for mode.
- **Computation**: Inside `null_optional_write`. Logic depends on `mode`.
- **Synchronization**: None required (single-threaded algorithmic simulation).
- **Output**: In `main`, print result or "invalid".

## Observable behavior

**Input Consumption:**
1.  Reads exactly two command-line arguments: `argv[1]` (VALUE) and `argv[2]` (MODE).
2.  **Validation**:
    -   Must be exactly 3 args (`argc == 3`).
    -   VALUE must parse to integer in range `-99..=99`.
    -   MODE must parse to integer in range `0..=1`.
    -   No trailing whitespace or extra characters allowed (full string consumption).
    -   Leading `+` or `-` allowed. Non-digit start (except sign) invalid.

**Output:**
-   **Success/Computed**: Prints the returned `i32` followed by `\n`.
-   **Invalid CLI**: Prints `invalid\n`.
-   **None Result (Mode 1)**: Prints `none`? No, contract says "Print the returned integer... Print `invalid`... for `None`". Wait, let's re-read carefully. "Print the returned integer in base 10 followed by a newline." AND "Print `invalid` followed by a newline for invalid arguments or `None`."
    -   *Correction*: If `null_optional_write` returns `None`, print `invalid\n`.
-   **Exit Status**: Always `0`.
-   **Stderr**: Empty.

**C vs Rust Repair:**
-   C Mode 1: `output = NULL`, `*output = ...` (Undefined Behavior / Crash).
-   Rust Contract: Return `None` safely. Do not panic or crash.

## Step-by-step implementation

1.  **Argument Parsing**:
    -   Check `env::args().count() == 3`. If not, print "invalid\n" and exit(0).
    -   Iterate args. Skip `argv[0]` (program name). Take index 1 and 2.
    -   Parse string to `i64` using `str::parse::<i64>()`. Handle parse error -> invalid.
    -   Validate VALUE is in `-99..=99`. If out of bounds -> invalid.
    -   Validate MODE is in `0..=1`. If out of bounds -> invalid.

2.  **Invoke Helper**:
    -   Call `null_optional_write(value as i32, mode as u8)`.

3.  **Helper Logic (`null_optional_write`)**:
    -   **Input Check**: Verify `value` is in `-99..=99` and `mode` is `0` or `1`.
        -   *Note*: The contract says "reject values outside... with None". While CLI does this, the helper should also do it because Kani calls it directly.
        -   If `mode == 0`:
            -   Compute `result = value + 8`.
            -   Check for overflow? C uses signed int. `-99 + 8` is safe. `99 + 8` is safe. No overflow possible within `i32`.
            -   Return `Some(result)`.
        -   If `mode == 1`:
            -   Return `None`. (This replaces the pointer dereference UB).

4.  **Output Handling**:
    -   Match on helper result:
        -   `Some(val)` -> Print `val` followed by `\n`.
        -   `None` -> Print `"invalid"` followed by `\n`.

5.  **Exit**:
    -   Exit with status code `0`.

## Rust ownership and safety decisions

**Pointers & Allocations:**
-   C uses a stack variable `stored` for mode 0. In Rust, we simply return the `i32` value directly (`Option<i32>`). No manual memory management is needed.
-   Avoid `Option<&mut i32>` for the return type of the helper if possible, as it implies external allocation. Returning `Option<i32>` by value is safer and simpler for this standalone utility.

**Safety**:
-   **Overflow**: Although inputs are bounded to `-99..=99`, adding `8` will not overflow `i32`. However, using `checked_add` or relying on debug/release semantics? C wraps/behaves predictably for small ints. Rust's `+` panics in debug if overflow (by default since 1.56? No, only if defined as such or via `unwrap`). Actually, standard `i32::wrapping_add` or just `+` in release is fine, but to be strictly safe and consistent across builds without panics on unexpected large inputs (if verifier passes huge ints), use `wrapping_add`?
    -   *Constraint*: Helper must reject values outside `-99..=99`. If the helper rejects them, we never compute. So `value + 8` is always safe mathematically within `i32`. We can use standard `+`.

**Types**:
-   Use `i32` for value.
-   Use `u8` for mode.
-   Use `Option<i32>` for return.

## Boundary cases and verification

1.  **Valid Mode 0 (Min/Max)**:
    -   Input: `-99 0`. Calc: `-99 + 8 = -91`. Output: `-91\n`.
    -   Input: `99 0`. Calc: `99 + 8 = 107`. Output: `107\n`.
2.  **Valid Mode 1 (Repaired UB)**:
    -   Input: `50 1`. Helper returns `None`. Output: `invalid\n`.
3.  **Invalid Mode**:
    -   Input: `50 2`. Parse fails range check. Output: `invalid\n`.
4.  **Value Out of Range**:
    -   Input: `100 0`. Parse succeeds but validation fails. Output: `invalid\n`.
5.  **Non-Integer Args**:
    -   Input: `abc 0`. Parse error. Output: `invalid\n`.
6.  **Missing Args**:
    -   Input: `50`. Count != 3. Output: `invalid\n`.
7.  **Kani Direct Call (Helper)**:
    -   Caller: `null_optional_write(i32::MAX, 0)`.
    -   Helper checks range: Rejects -> Returns `None`.
    -   *Note*: The contract explicitly says "reject values outside... with None". This ensures the helper is robust against verifier fuzzing.
