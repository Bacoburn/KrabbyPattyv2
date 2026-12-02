## Rust interface

### Public Types and Function Signatures
The contract exposes exactly one public function at the crate root:

```rust
pub fn oob_length_copy(value: i32, mode: u8) -> Option<i32>
```

### Call Graph and Responsibility Assignment
1.  **`main` (CLI Entry Point)**:
    *   Parses `argv` for exactly two arguments (`VALUE`, `MODE`).
    *   Validates range for `VALUE` (`-99..=99`) and `MODE` (`0..=1`).
    *   Calls `oob_length_copy(value, mode)`.
    *   Handles the `Option<i32>` result: prints the integer or `"invalid"`.
    *   Exit status must be `0` for all valid CLI paths.

2.  **`oob_length_copy` (Core Helper)**:
    *   **Input Validation**: Rejects `value` outside `-99..=99` and `mode` not in `{0, 1}` by returning `None`. This ensures safety when called by the verifier with extreme values.
    *   **Computation**: Implements the copy logic. For Mode 0, it copies 3 elements from a source buffer to a 4-element destination buffer. For Mode 1, it returns `None` explicitly (repairs C's undefined behavior).
    *   **Safety**: Uses checked slicing (`get`) and `copy_from_slice` to ensure bounds safety.

## Observable behavior

### Input Consumption
*   **Source**: Command-line arguments (`argv[1]`, `argv[2]`).
*   **Parsing Rules**:
    *   Base-10 integers with optional leading `+` or `-`.
    *   No whitespace allowed before or after the number.
    *   `VALUE`: Must be in `-99..=99`.
    *   `MODE`: Must be `0` or `1`.
    *   Invalid parsing (non-digit, out of range, extra characters) results in `None` handling in `main`.

### Output and Exit Status
*   **Success Mode 0**: Prints `<computed_sum>\n` followed by exit status `0`.
*   **Mode 1 / Invalid Inputs**: Prints `"invalid\n"` followed by exit status `0`.
    *   *Note*: Even if the CLI arguments are valid, if `oob_length_copy` returns `None` (e.g., Mode 1), `main` prints `"invalid"`.
*   **Argument Count Mismatch**: If `argc != 3`, prints `"invalid\n"` and exits with `0`.
*   **Stderr**: Must remain empty (`""`) for all paths.

### Computation Logic (Mode 0)
1.  Source array: `[value, value+1, value+2, value+3, value+4]`
2.  Destination array capacity: 4 elements.
3.  Copy length: 3 elements (`source[0..3]` to `destination[0..3]`).
4.  Result: `destination[0] + destination[1] + destination[2]` which equals `value + (value+1) + (value+2) = 3*value + 3`.

### Repaired Behavior for Mode 1
*   C behavior: Undefined (buffer overflow).
*   Rust behavior: Return `None`. `main` treats this as `"invalid"`.

## Step-by-step implementation

1.  **Implement `oob_length_copy`**:
    *   **Pre-condition Check**: If `value < -99 || value > 99` OR `mode != 0 && mode != 1`, return `None`.
    *   **Mode Dispatch**:
        *   **If `mode == 1`**: Return `None` immediately. This repairs the UB defined in C.
        *   **If `mode == 0`**: Proceed to computation.
    *   **Source Construction**: Create an array `[value, value + 1, value + 2, value + 3, value + 4]`. Since `value` is bounded by `-99..=99`, no arithmetic overflow occurs on standard `i32`.
    *   **Destination Allocation**: Create a fixed-size array `[0; 4]`.
    *   **Copy Operation**:
        *   Get slice `src_slice = source.get(0..3)` (should succeed).
        *   Get slice `dst_slice = destination.get_mut(0..3)` (should succeed).
        *   Call `dst_slice.copy_from_slice(src_slice)`.
    *   **Summation**: Calculate `result = dst[0] + dst[1] + dst[2]`.
    *   **Return**: Return `Some(result)`.

2.  **Implement `main`**:
    *   Access `std::env::args()`.
    *   Check length is exactly 3 (program name + 2 args). If not, print `"invalid"` and exit(0).
    *   Parse `argv[1]`:
        *   Use `parse::<i32>()` or manual validation to ensure it matches `-99..=99`.
        *   Ensure no trailing characters (if using `parse`, this is handled; if manual, check bounds).
        *   If parsing fails or out of range, print `"invalid"` and exit(0).
    *   Parse `argv[2]`:
        *   Parse as integer. Must be `0` or `1`.
        *   If parsing fails or not in `{0, 1}`, print `"invalid"` and exit(0).
    *   Call `result = oob_length_copy(value, mode)`.
    *   If `result.is_some()`, print `"{result}\n"`.
    *   Else, print `"invalid\n"`.
    *   Exit with status `0`.

## Rust ownership and safety decisions

### Array vs. Slice Handling
*   **Source**: Use a fixed-size array `[i32; 5]` on the stack. It is constructed locally within the helper and dropped automatically.
*   **Destination**: Use a fixed-size array `[i32; 4]`. Initialized to zeros `[0; 4]`.
*   **Slicing**: Use `get(start..end)` to obtain slices. This returns `Option<&[T]>` or `Option<&mut [T]>`, providing safe bounds checking at runtime. If the slice is out of bounds (should not happen in Mode 0 with correct logic), return `None`.

### Arithmetic Safety
*   The source elements are `value + offset`. Given `value \in [-99, 99]`, the maximum element is `103` and minimum is `-95`. This fits comfortably within `i32`. No wrapping or checked arithmetic is needed for the source construction.
*   The sum `3 * value + 3` also fits within `i32`.

### Memory Management
*   No heap allocations (`Vec`, `Box`) are required. Stack arrays are sufficient and more efficient.
*   Ownership of the source array stays local to the computation scope.

## Boundary cases and verification

### Representative Inputs

| Input (VALUE MODE) | Expected Output | Branch/Invariant Exercised |
| :--- | :--- | :--- |
| `0 0` | `3` | Mode 0, center value. Sum: $0+1+2=3$. |
| `99 0` | `300` | Mode 0, max value. Sum: $99+100+101=300$. |
| `-99 0` | `-294` | Mode 0, min value. Sum: $-99+-98+-97=-294$. |
| `50 1` | `invalid` | Mode 1 repair path. Returns `None`. |
| `50 2` | `invalid` | Invalid mode input (CLI rejection). |
| `100 0` | `invalid` | Value out of range (-99..=99). |
| `-100 0` | `invalid` | Value out of range. |
| `50` | `invalid` | Missing argument (argc check). |
| `abc 0` | `invalid` | Non-integer parsing failure. |
| `50 01` | `invalid` | Trailing character in MODE parsing. |

### Verification Properties
*   **Invariant**: For Mode 0, the output is always $3 \times \text{value} + 3$.
*   **Safety**: `oob_length_copy` never panics because slice bounds are checked via `get()`.
*   **Completeness**: All `i32` and `u8` inputs to `oob_length_copy` yield a defined result (`Some` or `None`).
