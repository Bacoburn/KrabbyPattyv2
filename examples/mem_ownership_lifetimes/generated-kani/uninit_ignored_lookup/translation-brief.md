## Rust interface

The program exposes a single public function and a `main` entry point.

**Public API:**
```rust
pub fn uninit_ignored_lookup(value: i32, mode: u8) -> Option<i32>
```

**Internal/Helper logic (conceptual):**
While the contract only specifies `uninit_ignored_lookup`, the `main` function must implement parsing and formatting logic to satisfy the CLI requirements. The computation logic from C (`compute`) is replaced by the safe semantics defined in the contract for `uninit_ignored_lookup`.

**Call Graph:**
1.  `main`:
    *   Parses `argv[1]` into `value: i32` (range `-99..=99`).
    *   Parses `argv[2]` into `mode: u8` (range `0..=1`).
    *   Calls `uninit_ignored_lookup(value, mode)`.
    *   Prints result to `stdout`.

**Responsibility Split:**
*   **Parsing**: Handled in `main` (argument validation).
*   **Computation**: Handled inside `uninit_ignored_lookup`.
*   **Synchronization**: None required (single-threaded, no shared state).
*   **Output**: Handled in `main` (`println!`).

## Observable behavior

**Input Consumption:**
*   Reads exactly 2 command-line arguments (`argv[1]`, `argv[2]`).
*   Each argument is a base-10 integer with an optional leading `+` or `-`.
*   No whitespace is allowed within the number strings.
*   Trailing data (e.g., `12a`) makes the argument invalid.

**Validation Logic:**
1.  **Argument Count**: If `argc != 3`, exit immediately.
2.  **Value Parsing**:
    *   Range: `-99` to `99`.
    *   Invalid if outside range or non-numeric characters present.
3.  **Mode Parsing**:
    *   Range: `0` to `1`.
    *   Invalid if outside range or non-numeric characters present.

**Output Rules:**
*   **Success Case (Valid Inputs)**:
    *   Mode `0`: Print `2 * value` followed by a newline.
    *   Mode `1`: Print `invalid` followed by a newline (because `uninit_ignored_lookup` returns `None`).
*   **Failure Case (Invalid Inputs)**:
    *   Print `invalid` followed by a newline.
*   **Exit Status**: Always `0` (success) in both valid and invalid input paths.
*   **Stderr**: Empty (`""`).

**Repaired Behavior Note:**
The C code has Undefined Behavior for Mode `1` because it reads an uninitialized `result`. The Rust contract explicitly repairs this by defining the return as `None`, which maps to the string `"invalid"` in the output logic.

## Step-by-step implementation

1.  **Implement `uninit_ignored_lookup`**:
    *   **Signature**: `pub fn uninit_ignored_lookup(value: i32, mode: u8) -> Option<i32>`
    *   **Validation**: Check if `value` is in `-99..=99`. If not, return `None`. (Note: The contract says "Return None for any value or mode outside those ranges". Since the input types are `i32` and `u8`, we must check bounds explicitly).
    *   **Mode Logic**:
        *   If `mode == 0`: Calculate `result = value.wrapping_mul(2)`. Return `Some(result)`.
        *   If `mode == 1`: Return `None`. (This replaces the C UB with a defined miss).
        *   If `mode` is neither `0` nor `1` (i.e., `2..=255`): Return `None`.
    *   **Arithmetic Safety**: Use `wrapping_mul` or checked arithmetic. Since max input is 99, `99*2 = 198` fits in `i32`, so standard multiplication is safe from overflow for valid inputs. However, using `checked_mul` allows us to return `None` on overflow if we decide to expand ranges later, but strictly per contract, `Some(2*value)` is correct for mode 0.

2.  **Implement `main`**:
    *   Access `std::env::args()`.
    *   Check iterator length. If not exactly 3 elements (including program name), print `"invalid"` and return.
        *   *Wait*: Contract says "Read exactly two command-line arguments". Standard `argv[0]` is the program name. So check `argc != 3`.
    *   **Parse Value (`argv[1]`)**:
        *   Use `i32::from_str_radix` or manual parsing to avoid locale issues, but `str.parse::<i32>()` is standard.
        *   Validate the string contains only optional sign and digits. `parse::<i32>()` handles this generally but might allow leading zeros in some contexts? No, standard parse is fine for base 10 integers.
        *   Check if the result is within `-99..=99`. If not, set a flag to print `"invalid"`.
    *   **Parse Mode (`argv[2]`)**:
        *   Parse as `u8`.
        *   Check if result is `0` or `1`. If not, set flag to print `"invalid"`.
    *   **Execution**:
        *   If parsing failed (out of bounds or format error), call `println!("invalid");` and return.
        *   If parsing succeeded, call `let res = uninit_ignored_lookup(value, mode);`.
        *   Match `res`:
            *   `Some(v)` -> `println!("{}", v);`
            *   `None` -> `println!("invalid");`

3.  **Refinement on Input Parsing**:
    *   The C code uses `strtol` with manual checks for start/end pointers.
    *   Rust equivalent:
        ```rust
        fn parse_signed_i32(s: &str) -> Option<i32> {
            if s.is_empty() { return None; }
            // Check valid chars: optional sign, then digits
            let bytes = s.as_bytes();
            let start = if bytes[0] == b'+' || bytes[0] == b'-' { 1 } else { 0 };
            if start >= bytes.len() || !bytes[start..].iter().all(|&b| b.is_ascii_digit()) {
                return None;
            }
            s.parse::<i32>().ok().filter(|&v| v >= -99 && v <= 99)
        }

        fn parse_u8_mode(s: &str) -> Option<u8> {
            if s.is_empty() { return None; }
            let bytes = s.as_bytes();
            let start = if bytes[0] == b'+' || bytes[0] == b'-' { 1 } else { 0 };
            if start >= bytes.len() || !bytes[start..].iter().all(|&b| b.is_ascii_digit()) {
                return None;
            }
            let v = s.parse::<u32>().ok()?;
            if v <= 1 { Some(v as u8) } else { None }
        }
        ```
    *   Note: `str.parse()` allows leading zeros (e.g., "09"). The C code's `strtol` also handles this. The contract says "base-10 integer", so standard parsing is compliant.

4.  **Output**:
    *   Ensure newlines are present (`println!`).
    *   Exit with code 0 explicitly (`std::process::exit(0)`) or just let `main` return naturally (Rust main returns zero by default).

## Rust ownership and safety decisions

**Pointers and Allocations:**
*   C uses `char **argv`. Rust uses `Vec<String>` from `std::env::args()`.
*   Ownership moves from the OS to the vector. Strings are heap-allocated but managed automatically.

**Initialization Rules:**
*   The critical bug in C is reading an uninitialized `int result` when `lookup` fails.
*   In Rust, we use `Option<i32>` to represent the presence or absence of a value. This completely eliminates uninitialized memory reads.
*   `None` is used for "miss" or "error".

**Safe Types:**
*   `i32` for values.
*   `u8` for mode.
*   `Option<i32>` for the return type, replacing the C pattern of "return code + out parameter".

**Bounds and Conversions:**
*   Input parsing must strictly enforce `-99..=99` for value and `0..=1` for mode.
*   Use `s.parse()` which returns `Result`. Check `.is_ok()` or use `?` operator early exit.

**Trait Imports:**
*   `std::str::FromStr` (via `use std::str::FromStr;`) if using manual parsing traits, but standard `parse()` method on `&str` is sufficient without explicit import in modern Rust if prelude is used (which it is).
*   `std::env` for arguments.
*   `std::io` not strictly needed for `println!`, but good practice to know `Write` traits if custom output were needed.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0 (Positive)**:
    *   Input: `10 0`
    *   Output: `20`
    *   Branch: `mode == 0`, valid value.
2.  **Valid Mode 0 (Negative)**:
    *   Input: `-50 0`
    *   Output: `-100`
    *   Branch: `mode == 0`, negative value.
3.  **Valid Mode 0 (Boundary Value)**:
    *   Input: `99 0`
    *   Output: `198`
    *   Branch: Max valid value.
4.  **Invalid Mode 1 (Repaired UB)**:
    *   Input: `50 1`
    *   Output: `invalid`
    *   Branch: `mode == 1`, returns `None`.
5.  **Out of Range Value**:
    *   Input: `100 0`
    *   Output: `invalid`
    *   Branch: Value > 99.
6.  **Negative Mode**:
    *   Input: `50 -1` (Parsed as unsigned? C allows negative sign in string for u8 parse? No, `strtol` parses signed long then casts. If the string is "-1", `strtol` gives -1. The C code checks `value > maximum` where max is 1. -1 < 0, so it returns 0 (failure). In Rust, parsing "-1" as `u8` fails directly.)
    *   Let's trace C for `-1 0`: `parse_arg` sees `-`, parses -1. `value < minimum (0)` is true. Returns 0. `main` prints "invalid".
    *   Rust: `"-1".parse::<u8>()` returns Err. Handled as invalid. Output: `invalid`.
7.  **Non-numeric Mode**:
    *   Input: `50 abc`
    *   Output: `invalid`
8.  **Trailing Data**:
    *   Input: `50 1abc`
    *   Output: `invalid`
    *   C: `strtol` stops at 'a'. `end != '\0'`. Returns failure.
9.  **Empty Arguments**:
    *   Input: ` 0` (empty first arg) or just `50` (missing second).
    *   Output: `invalid`
10. **Value Boundary -99**:
    *   Input: `-99 0`
    *   Output: `-198`

**Verification Properties:**
*   Ensure that for Mode 1, no value is ever printed (always "invalid").
*   Ensure that invalid arguments always result in exit code 0 and no stderr output.
*   Ensure that the arithmetic `2 * value` is exact for all valid inputs (no overflow checks needed for `i32` with range `-99..=99`).
