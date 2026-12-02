## Rust interface

The crate must expose exactly one public function at its root:

```rust
pub fn null_callback(value: i32, mode: u8) -> Option<i32>
```

**Callers:**
*   `main` (or equivalent entry point) calls `null_callback`, parses CLI args, and handles output.
*   The verifier/Kani harness calls `null_callback` directly with arbitrary `i32` and `u8` values to prove correctness across the entire domain.

**Responsibility Split:**
*   **Parsing**: Done in `main`. Must extract exactly two `i32` arguments from `argv`. Reject invalid formats or out-of-bounds values by exiting with status 0 and printing "invalid".
*   **Computation**: Inside `null_callback`.
    *   Input validation: Reject if `value` is outside `-99..=99` or `mode` is not `0` or `1`.
    *   Logic: If `mode == 0`, compute `2 * value + 1`. If `mode == 1`, return `None`.
*   **Synchronization**: None required (single-threaded).
*   **Output**: Done in `main`. Print the resulting integer followed by a newline if `Some`, or "invalid" followed by a newline if `None` or parsing fails.

## Observable behavior

**Input Consumption:**
1.  Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
2.  Each argument is parsed as a base-10 integer.
    *   Allows optional leading `+` or `-`.
    *   Requires all characters to be digits (after the optional sign).
    *   Rejects trailing non-null bytes, empty strings, or non-digit prefixes.
3.  **Limits**:
    *   First argument (`value`) must be in range `[-99, 99]`.
    *   Second argument (`mode`) must be in range `[0, 1]`.

**Success Path:**
*   **Mode 0**: Computes `2 * value + 1`. Prints the result as a base-10 integer followed by `\n`. Exit status `0`, empty `stderr`.
*   **Mode 1**: Returns `None` (repaired behavior). Prints "invalid\n". Exit status `0`, empty `stderr`.

**Failure Paths:**
*   Wrong number of arguments (`argc != 3`).
*   Parsing failure for either argument.
*   Out-of-bounds values after parsing (outside `[-99, 99]` or `[0, 1]`).
*   **Output**: Prints "invalid\n". Exit status `0`, empty `stderr`.

**Note**: The C code returns exit status `0` for *all* cases, including invalid input. This must be preserved in Rust.

## Step-by-step implementation

1.  **Define the Helper Function**:
    *   Create `pub fn null_callback(value: i32, mode: u8) -> Option<i32>`.
    *   **Pre-conditions/Validation**:
        *   Check if `mode != 0 && mode != 1`. If true, return `None`.
        *   Check if `value < -99 || value > 99`. If true, return `None`.
    *   **Logic**:
        *   Define a callback closure or function pointer `callback: Option<fn(i32) -> i32>`.
        *   If `mode == 0`, set `callback = Some(scale)` where `scale(x) = 2 * x + 1`.
        *   If `mode == 1`, set `callback = None` (represents the absent callback).
    *   **Execution**:
        *   If `callback.is_some()`, call it with `value` and return the result.
        *   Else, return `None`.

2.  **Implement Main Entry Point**:
    *   Import `std::env; std::process::exit`.
    *   Get args via `std::env::args().collect::<Vec<String>>()`.
    *   Check if `args.len() != 3`. If so, print "invalid\n" and exit `0`.

3.  **Parse Arguments**:
    *   Helper function or inline logic to parse `String` to `i32`.
    *   **Parsing Logic**:
        *   Iterate characters. Handle optional leading sign.
        *   Parse digits using `s.parse::<i32>()`. Note: Standard Rust `parse` does not allow trailing garbage implicitly if checking bounds, but we need to mimic C's strictness regarding end-of-string.
        *   Actually, simpler approach for "no whitespace" and "base-10": Use `s.parse::<i32>()` which handles signs and digits. Then check range.
        *   **Crucial Check**: The C code uses `strtol` and checks `*end == '\0'`. This means `"10 "` or `"10a"` is invalid. Rust's `parse::<i32>()` will fail on trailing non-digits anyway? No, it doesn't exist as a direct analog to check the tail without splitting.
        *   Better: Use `s.trim()`? No, whitespace inside isn't allowed.
        *   Implementation detail: Check if `s.chars().all(|c| c.is_ascii_digit() || (i == 0 && (c == '+' || c == '-')))` logic is tricky.
        *   Simpler: Try `s.parse::<i32>()`. If it fails, invalid. If it succeeds, check if the string was fully consumed? No, `parse` consumes all valid digits. `"123abc"` fails to parse in Rust? Yes, `FromStr` trait on primitives rejects trailing non-digits. So `s.parse::<i32>().is_ok()` is sufficient for format validity, provided we check range next.
        *   Wait, `parse::<i32>()` accepts `" 123 "` (whitespace) in some contexts? No, standard library `FromStr` for integers does **not** allow leading/trailing whitespace. It expects strict digit strings with optional sign. This matches the C `strtol` behavior if we assume the input args are clean tokens from argv.
    *   Parse `value_str` to `i32`. If error, print "invalid\n", exit 0.
    *   Parse `mode_str` to `i32` (then cast to u8). If error, print "invalid\n", exit 0.
    *   Check `value` in `-99..=99`. If not, print "invalid\n", exit 0.
    *   Check `mode` in `0..=1`. If not, print "invalid\n", exit 0.

4.  **Compute and Output**:
    *   Call `null_callback(value, mode)`.
    *   Match on result:
        *   `Some(res)` -> `println!("{}", res)`
        *   `None` -> `println!("invalid")`
    *   Exit with status `0`.

## Rust ownership and safety decisions

*   **Pointer to Function**: The C code uses `int (*transform)(int) = NULL`. In Rust, this maps to `Option<fn(i32) -> i32>`. Using `Option` prevents null pointer dereferencing at the language level.
*   **Allocations**: None required. Strings from `env::args()` are owned by the OS/vec, not allocated per-se for logic. We can work with `&str` references.
*   **Signed Arithmetic**: `2 * value + 1` uses i32. In Rust, this is checked arithmetic by default (panics on overflow in debug) or wrapping/saturating in release? No, standard integer operations are two's complement and wrap in release builds but panic in debug if overflow is detected via env vars or by default in some contexts? Actually, in Rust 2021, `*` and `+` on primitives **panic** in debug builds on overflow and **wrap** in release builds. The C code uses undefined behavior for mode 1, but defined arithmetic for mode 0.
    *   Since `value` is bounded to `-99..=99`, `2 * value + 1` ranges from `-197` to `199`. This **cannot** overflow `i32`. Overflow handling is irrelevant here due to input bounds, but we must ensure the bounds check happens *before* any potential overflow logic (though there is none here).
*   **Type Conversions**: `mode` from CLI is parsed as `i32`, then cast to `u8`. The helper takes `u8`. This is safe because we validated range `[0, 1]` before casting.

## Boundary cases and verification

**Representative Inputs:**

| Input (VALUE MODE) | Expected Output | Branch/Invariant Exercised |
| :--- | :--- | :--- |
| `0 0` | `1` | Min value, Mode 0 transform |
| `99 0` | `199` | Max valid value, Mode 0 transform |
| `-99 0` | `-197` | Min valid value, Mode 0 transform |
| `50 1` | `invalid` | Mode 1 (repaired null callback) |
| `0 1` | `invalid` | Mode 1 with min value |
| `100 0` | `invalid` | Value out of bounds (>99) |
| `-100 0` | `invalid` | Value out of bounds (<-99) |
| `50 2` | `invalid` | Mode out of bounds (>1) |
| `50 -1` | `invalid` | Mode out of bounds (<0) |
| `abc 0` | `invalid` | Non-integer input for value |
| `50 abc` | `invalid` | Non-integer input for mode |
| `50` | `invalid` | Missing argument (argc != 3) |
| `50 0 0` | `invalid` | Extra argument (argc != 3) |

**Verification Properties:**
1.  **Invariant**: If `null_callback` returns `Some(x)`, then `mode == 0` and `value \in [-99, 99]`.
2.  **Invariant**: If `null_callback` returns `None`, then either `value \notin [-99, 99]` or `mode \notin [0, 1]` or `mode == 1`.
3.  **Safety**: The function `null_callback` must not panic for any `i32`/`u8` input because all arithmetic is bounds-checked against the small range `-99..=99`, which cannot overflow `i32`.
4.  **Repaired Behavior**: Mode 1 explicitly returns `None` instead of crashing (as in C). This must be verified by checking that `null_callback(0, 1)` is `None`.
