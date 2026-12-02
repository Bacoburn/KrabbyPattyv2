## Rust interface

The contract requires exposing a single public helper at the crate root:

```rust
pub fn str_search_unterminated(value: i32, mode: u8) -> Option<i32>
```

**Usage in `main`:**
*   `main` must parse exactly two command-line arguments (`argv[1]` and `argv[2]`) as base-10 integers.
*   Validate `value` is within `-99..=99` and `mode` is within `0..=1`.
*   Call `str_search_unterminated(value, mode)`.
*   If the helper returns `None`, print `"invalid\n"` to stdout.
*   If the helper returns `Some(result)`, print `"{result}\n"` to stdout.
*   Exit with status 0 and empty stderr for all valid CLI paths (including "invalid" output).

**Responsibility breakdown:**
*   **Parsing/Validation**: `main` handles CLI argument parsing and range checks (`-99..=99`, `0..=1`).
*   **Computation**: `str_search_unterminated` handles the core logic: creating the byte slice, searching for `':'`, and returning the index or `None`.
*   **Output**: `main` handles printing the result or "invalid".

## Observable behavior

**Input Consumption:**
*   Reads exactly two strings from `std::env::args()` (indices 1 and 2).
*   Parses each as a signed decimal integer.
*   **Constraints**: 
    *   `VALUE` must be in `-99..=99`.
    *   `MODE` must be `0` or `1`.
    *   No whitespace allowed within the number representation (standard `i64::from_str` behavior).
    *   Optional leading `+` or `-`.

**Output:**
*   **Success (Valid Input)**: 
    *   Mode 0: Prints `"1\n"` (index of colon).
    *   Mode 1: Prints `"invalid\n"` (contract specifies "invalid" for `None` return from helper).
*   **Failure (Invalid Args)**: 
    *   If parsing fails, args are missing/mismatched, or values are out of range: Prints `"invalid\n"`.
*   **Exit Status**: Always `0`.
*   **Stderr**: Always empty.

**Detailed Helper Behavior (`str_search_unterminated`):**
*   **Rejection**: Returns `None` if `value` not in `-99..=99` OR `mode` not in `{0, 1}`.
*   **Mode 0**: 
    *   Constructs bytes: `['A', ':', ('0' + abs(value)%10), '\0']`.
    *   Searches for `':'`. Found at index 1.
    *   Returns `Some(1)`.
*   **Mode 1 (Repaired UB)**: 
    *   Constructs bytes: `['A', 'B', ('0' + abs(value)%10), 'X']`.
    *   Searches for `':'`. Not found.
    *   Returns `None` (contract repair for C's undefined behavior).

## Step-by-step implementation

1.  **Implement `str_search_unterminated`**:
    *   **Precondition Checks**: Immediately return `None` if `value < -99 || value > 99`. Return `None` if `mode != 0 && mode != 1`.
    *   **Data Construction**: 
        *   Calculate the third byte: `(abs(value) % 10) as u8 + b'0'`. Note: Use `value.abs()` or manual absolute calculation for `i32::MIN` edge case if needed, though `-99..=99` is safe for `abs()`.
        *   Construct a `Vec<u8>` or `[u8; 4]` buffer.
            *   Index 0: `b'A'` (65)
            *   Index 1: If `mode == 0`, `b':'` (58), else `b'B'` (66).
            *   Index 2: The calculated digit byte.
            *   Index 3: If `mode == 0`, `0` (NUL), else `b'X'` (88).
    *   **Search**: Use `buffer.iter().position(|&b| b == b':')`.
        *   If `Some(idx)`, return `Some(idx as i32)`.
        *   If `None`, return `None`.

2.  **Implement `main`**:
    *   Get args via `std::env::args().collect::<Vec<String>>()`.
    *   Check `args.len() == 3`. If not, print `"invalid\n"` and exit 0.
    *   Parse `args[1]` as `i32` using `str.parse::<i32>()`. Handle `ParseIntError` by printing `"invalid\n"` and exiting 0.
    *   Parse `args[2]` as `u8` (or `i32` then cast/check) using `str.parse::<i32>()`. Handle error similarly.
    *   **Validation**: 
        *   Check if parsed `value` is in `-99..=99`. If not, print `"invalid\n"` and exit 0.
        *   Check if parsed `mode` is `0` or `1`. If not, print `"invalid\n"` and exit 0.
    *   **Call Helper**: Invoke `str_search_unterminated(value, mode as u8)`.
    *   **Output**: 
        *   Match on the result:
            *   `Some(res)` -> `println!("{}", res);`
            *   `None` -> `println!("invalid");`

## Rust ownership and safety decisions

*   **Input Parsing**: Use `str::parse::<i32>()`. This handles signedness and range checks internally, but we must manually enforce the contract's specific bounds (`-99..=99`, `0..=1`) because the C code used `strtol` with min/max constraints.
*   **Buffer Allocation**: 
    *   Use `[u8; 4]` or a small `Vec<u8>` allocated on the stack. Since the size is fixed at compile time, `[u8; 4]` is preferred for zero-allocation overhead.
    *   No raw pointers are needed. The search logic uses iterator methods which are safe.
*   **Index Conversion**: `.position()` returns `Option<usize>`. Convert `usize` to `i32` using `as i32`. This is safe because the buffer length is 4, so indices are 0-3, fitting easily in `i32`.
*   **Absolute Value**: `value.abs()` for `i32` panics on `i32::MIN` (-2147483648) in Rust. However, the input is clamped to `-99..=99`, so `abs()` is safe and will not panic.
*   **Mode Handling**: `mode` is `u8`. Use simple equality checks `mode == 0` and `mode == 1`. No need for complex switch logic.

## Boundary cases and verification

*   **Value Limits**:
    *   `value = -99`: `abs(-99) % 10 = 9`. Byte: `'9'`. Mode 0 -> `['A', ':', '9', '\0']`. Index of ':' is 1. Returns `Some(1)`.
    *   `value = 99`: `abs(99) % 10 = 9`. Byte: `'9'`. Mode 0 -> `['A', ':', '9', '\0']`. Index of ':' is 1. Returns `Some(1)`.
    *   `value = 0`: `abs(0) % 10 = 0`. Byte: `'0'`. Mode 0 -> `['A', ':', '0', '\0']`. Index of ':' is 1. Returns `Some(1)`.
    *   `value = -100`: Out of bounds. Helper returns `None`. CLI prints `"invalid"`.
    *   `value = 100`: Out of bounds. Helper returns `None`. CLI prints `"invalid"`.
*   **Mode Limits**:
    *   `mode = 0`: Defined path. Finds colon at 1.
    *   `mode = 1`: Undefined behavior in C, repaired to return `None` in Rust. CLI prints `"invalid"`.
    *   `mode = 2`: Out of bounds for mode. Helper returns `None`. CLI prints `"invalid"`.
    *   `mode = 0xFF`: Out of bounds. Helper returns `None`. CLI prints `"invalid"`.
*   **Empty/Invalid Args**:
    *   Missing args: CLI prints `"invalid"`.
    *   Non-numeric arg (e.g., "abc"): Parse fails. CLI prints `"invalid"`.
    *   Extra whitespace (e.g., " 1"): `parse()` fails. CLI prints `"invalid"`.
    *   Trailing data (e.g., "10x"): `parse()` fails. CLI prints `"invalid"`.
*   **Contract Verification Properties**:
    *   For all `i32` values and `u8` modes, `str_search_unterminated` must return `None` if outside bounds or mode != 0/1.
    *   For `mode == 0`, it must always return `Some(1)`.
    *   For `mode == 1`, it must always return `None`.
