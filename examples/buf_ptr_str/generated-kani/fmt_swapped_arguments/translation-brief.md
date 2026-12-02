## Rust interface

```rust
pub fn fmt_swapped_arguments(value: i32, mode: u8) -> Option<i32>
```

**Call Site:** The `main` function must parse command-line arguments and call `fmt_swapped_arguments`. If the helper returns `Some(val)`, print `count:{val}\n`. If it returns `None` or if CLI parsing fails, print `invalid\n`. All paths exit with status 0.

**Responsibility Split:**
1.  **CLI Parsing (`main`):** Parse two base-10 integers from `argv[1]` and `argv[2]`. Validate range `-99..=99` for the first and `0..=1` for the second. Convert to `i32` and `u8`.
2.  **Validation & Computation (`fmt_swapped_arguments`):** Check `value` in `-99..=99` and `mode` in `{0, 1}`. Return `None` if invalid. Compute result based on mode.
3.  **Output (`main`):** Format the result strictly as `count:{result}` or `invalid`.

## Observable behavior

**Input:**
*   Two string arguments from `std::env::args()`. Indices 1 and 2.
*   Parsing: Base-10 integer with optional leading `+` or `-`. No whitespace allowed inside the number. Must consume the entire string (no trailing characters).
*   Limits: First arg in `[ -99, 99 ]`. Second arg in `[ 0, 1 ]`.

**Output:**
*   **Success:** `stdout` contains exactly `count:{value + 9}` followed by `\n`. `stderr` is empty. Exit code `0`.
*   **Invalid CLI Args/Mode/Value:** `stdout` contains exactly `invalid\n`. `stderr` is empty. Exit code `0`.

**Modes in C vs Rust Contract:**
*   **C Mode 0 (`printf("%s:%d\n", "count", reading)`):** Prints `count:value+9`. This is the safe, intended path.
*   **C Mode 1 (`printf("%s:%d\n", reading, "count")`):** Undefined Behavior (passing a string literal as format string pointer, expecting a format specifier `%d`).
*   **Rust Contract Repaired Mode 1:** The contract mandates that Mode 1 returns `Some(value + 9)` just like Mode 0. The Rust function must simply perform the arithmetic `value + 9` and return it, ignoring the C UB semantics.

## Step-by-step implementation

1.  **Entry Point (`main`)**
    *   Read arguments using `std::env::args()`. Ensure `len()` is at least 3. If not, jump to invalid output.
    *   Parse first argument string:
        *   Call a local helper or inline logic for `parse_i32(text, -99, 99)`.
        *   Logic: Iterate chars. Check if valid digit/sign format. Use `i32::from_str_radix` with manual bounds check on the parsed `i64` result to prevent overflow before clamping to range. Or use `str::parse::<i32>()` and catch error, then check range.
        *   If parse fails or out of range, set `valid = false`.
    *   Parse second argument string:
        *   Call `parse_u8(text, 0, 1)`.
        *   Logic: Similar parsing. If parse fails or out of range (`> 1`), set `valid = false`.
    *   If `!valid`, print `"invalid\n"` via `std::io::stdout().write_all(b"invalid\n").unwrap()` and return `0`.

2.  **Helper Call**
    *   Call `fmt_swapped_arguments(value, mode)`.

3.  **Helper Logic (`fmt_swapped_arguments`)**
    *   **Input Validation:**
        *   If `value < -99` or `value > 99`, return `None`.
        *   If `mode != 0` and `mode != 1`, return `None`.
    *   **Computation:**
        *   Calculate `res = value.checked_add(9)`. (Though with range -99..99, overflow is impossible for i32, but explicit check is good practice).
        *   Return `Some(res)`. Note: The contract says both modes return `value + 9`. The C logic difference is only in printing format string placement, which doesn't affect the integer result returned to the Rust caller.

4.  **Output**
    *   If `Some(res)` is returned:
        *   Format string: `format!("count:{}\n", res)`.
        *   Write to stdout. Return `0`.
    *   If `None` is returned (internal error, though CLI validation should catch most):
        *   Print `"invalid\n"`. Return `0`.

## Rust ownership and safety decisions

*   **Strings:** Use `String::from` or `&str` from `env::args()`. No heap allocation needed for small args if using direct slice parsing, but `parse::<i32>()` requires owned string or lifetime management. `std::process::args` yields `String`.
*   **Parsing Safety:** Use `i32::from_str_radix` or `str::parse`. To match C's `strtol` behavior strictly (handling `+`, `-`, digits):
    *   Check first char is `+`, `-`, or digit. If not, fail immediately.
    *   Convert to `i64` using `str::parse::<i64>()` to avoid intermediate overflow on `i32` boundary cases like `0x7fffffff` if the input were larger (though CLI limit is 99, the verifier might call with larger values). The contract says verifier calls helper directly.
    *   For `fmt_swapped_arguments`: The verifier may pass any `i32`. Inside the helper, we only care about `-99..=99`. We do not need to parse strings here. We take `i32` and `u8`.
*   **Arithmetic:** `value + 9` is safe from overflow for `i32` in the valid range. For the verifier passing arbitrary `i32`, if we were computing outside the allowed path, we might need `checked_add`, but since we reject values outside `-99..=99` before computing, it's always safe.
*   **Type Mapping:** C `int` -> Rust `i32`. C `char *` -> Rust `&str`. C `u8` mode -> Rust `u8`.

## Boundary cases and verification

**Helper (`fmt_swapped_arguments`) Verification:**
1.  **Boundary Values:**
    *   `value = -99, mode = 0`: Return `Some(-90)`.
    *   `value = 99, mode = 1`: Return `Some(108)`.
2.  **Invalid Inputs (Rejection):**
    *   `value = -100, mode = 0`: Return `None`.
    *   `value = 100, mode = 1`: Return `None`.
    *   `value = 50, mode = 2`: Return `None`.
    *   `value = 50, mode = 255`: Return `None`.
3.  **Contract Repair (Mode 1):**
    *   Ensure that `mode == 1` does not branch to UB or panic. It must behave identically to Mode 0 regarding the integer calculation.
4.  **CLI Verification:**
    *   Input `"abc" "0"`: Invalid (parse fail). Output `invalid`.
    *   Input `"50" "2"`: Invalid (range fail). Output `invalid`.
    *   Input `"10"` (missing arg): Invalid (arg count). Output `invalid`.
    *   Input `" 10" "0"`: Invalid (whitespace in arg, assuming strict C behavior).
    *   Input `"10.5" "0"`: Invalid (decimal point not allowed by C parser's `strtol`/digit check? C code checks `*text < '0' || *text > '9'`. A dot fails the initial sign/digit check if it's not a sign, but `strtol` handles dots as end. The C code: `if (*text != '+' && *text != '-' && (*text < '0' || *text > '9')) return 0;`. If input is `"10.5"`, first char `'1'` passes. `strtol` parses `10`, stops at `.`. `*end != '\0'` catches it. So invalid.
