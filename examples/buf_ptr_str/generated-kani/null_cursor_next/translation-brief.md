## Rust interface

The crate root must expose the following public API:

```rust
pub fn null_cursor_next(value: i32, mode: u8) -> Option<i32>
```

**Callers:**
*   **`main`**: Calls `null_cursor_next` to perform the core logic. It handles CLI parsing and output formatting.
*   **Kani/Verifier**: May call `null_cursor_next` directly with arbitrary `i32` and `u8` values to check preconditions and postconditions.

**Responsibilities:**
*   **Parsing**: Handled in `main` via `std::env::args`. The helper `null_cursor_next` assumes its inputs are valid integers but checks bounds.
*   **Validation**: Inside `null_cursor_next`, reject `value` outside `-99..=99` and `mode` not equal to `0` or `1`. Return `None`.
*   **Computation**: Mode 0 computes `value + 4`. Mode 1 returns `None` (repairing the C undefined behavior).
*   **Output**: In `main`, print `Some(v)` as `%d\n` or `"invalid\n"` on `None`/parse failure. Always exit with status 0.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments from `argv[1]` and `argv[2]`.
*   **Format**: Base-10 integers, optional leading `+` or `-`, no whitespace.
*   **Limits**: 
    *   `VALUE`: Must be in range `-99..=99`.
    *   `MODE`: Must be `0` or `1`.
*   **EOF/Trailing Data**: `strtol` equivalent checks for `end == start || *end != '\0'`. Any trailing characters make the argument invalid.
*   **Argument Count**: If `argc != 3`, input is invalid.

**Exit Status and Streams:**
*   **Success**: Exit status `0`. Stderr is empty.
*   **Invalid Input/Mode**: Print `"invalid\n"` to stdout. Exit status `0`. Stderr is empty.
*   **Computation Result (Mode 0)**: Print the integer result followed by `\n`. Exit status `0`.

**Repaired Behavior:**
*   In C, Mode 1 accesses `cursor->value` where `cursor` is `NULL` (Undefined Behavior).
*   In Rust, Mode 1 returns `None`, which maps to printing `"invalid"`. This is the contract's repaired path.

## Step-by-step implementation

1.  **Parse CLI Arguments in `main`**:
    *   Import `std::env`.
    *   Retrieve `args`: `let args: Vec<String> = std::env::args().collect();`.
    *   Check length: `if args.len() != 3 { println!("invalid"); return; }`.
    *   Parse `value` string (`args[1]`) into `i32`:
        *   Use `parse::<i32>()` or a manual check similar to C's `strtol` if strict digit validation is needed. Given the contract implies simple integer parsing, `str::parse` is sufficient provided we check for trailing chars if necessary. However, standard `parse` consumes all chars. To match C's `strtol` behavior strictly (no trailing non-whitespace), we might need to verify the string is a valid integer representation.
        *   *Simpler approach matching contract intent*: Use `i32::from_str_radix`. If parsing fails, print `"invalid"` and return.
    *   Parse `mode` string (`args[2]`) into `u8`:
        *   Similarly parse to `u8`. If it parses to something other than 0 or 1, the bounds check in step 2 will catch it, but strictly speaking, if the input is "2", it parses to 2. The C code rejects it via `parse_arg`. We should ensure the parsed `mode` is either 0 or 1 *before* calling the helper, or let the helper reject it. The contract says: "reject values... with None before computing". So passing `2` to the helper and getting `None` is correct.

2.  **Implement `null_cursor_next`**:
    *   **Signature**: `pub fn null_cursor_next(value: i32, mode: u8) -> Option<i32>`
    *   **Precondition Checks**:
        *   If `mode != 0 && mode != 1`, return `None`.
        *   If `value < -99 || value > 99`, return `None`.
    *   **Mode Handling**:
        *   `if mode == 0`:
            *   Compute `result = value + 4`.
            *   Return `Some(result)`.
        *   `if mode == 1`:
            *   Return `None` (Repaired undefined behavior).

3.  **Output Logic in `main`**:
    *   Call `let res = null_cursor_next(value, mode);`.
    *   If `res.is_some()`, print `"{:?}\n"`? No, print the integer: `println!("{}", res.unwrap());`.
    *   If `res.is_none()`, print `"invalid\n"`.

4.  **Refining Input Parsing for Exact C Behavior**:
    *   The C code uses `strtol` and checks if any non-numeric characters remain (except `\0`). Standard `i32::parse()` does this correctly (returns Err if trailing garbage).
    *   Range checks in `parse_arg`: `-99..=99` for value, `0..=1` for mode. The helper also checks these. To be efficient, we can check modes in `main` or rely on the helper. The contract says "Inside the helper... reject...". So the helper *must* do it.

## Rust ownership and safety decisions

**Pointers and Memory:**
*   C uses `struct node` on stack. `cursor` is a pointer.
*   Rust replaces this with `Option<i32>`. No manual pointer management or memory allocation is needed.
*   The "cursor" concept is abstracted into the control flow of the `Option`:
    *   Present cursor: `Some(v)`
    *   Absent successor/invalid mode: `None`

**Safe Types:**
*   `i32`: For values. Saturated arithmetic or wrapping isn't strictly required for `value + 4` within `-99..=99`, but since inputs are bounded, standard addition is safe from overflow.
    *   Max `value`: 99. `99 + 4 = 103`. Fits in `i32`.
    *   Min `value`: -99. `-99 + 4 = -95`. Fits in `i32`.
*   `u8`: For mode.

**Bounds and Conversions:**
*   Input strings must be valid base-10 integers.
*   The helper checks `value` range explicitly.
*   The helper checks `mode` equality explicitly.

**Cleanup:**
*   No resources to drop. Stack-only values.

## Boundary cases and verification

| Input (Value Mode) | Expected Output | Reason / Branch Exercised |
| :--- | :--- | :--- |
| `0 0` | `4\n` | Standard path, addition. |
| `99 0` | `103\n` | Upper bound addition. |
| `-99 0` | `-95\n` | Lower bound addition. |
| `50 1` | `invalid\n` | Mode 1 repairs UB (returns None). |
| `-50 1` | `invalid\n` | Mode 1 repairs UB. |
| `100 0` | `invalid\n` | Value out of bounds in helper. |
| `-100 0` | `invalid\n` | Value out of bounds in helper. |
| `50 2` | `invalid\n` | Mode out of bounds (rejected by helper). |
| `50 -1` | `invalid\n` (CLI) | CLI parse fails (u8 cannot be negative). |
| `abc 0` | `invalid\n` | Invalid integer format. |
| `50 ab` | `invalid\n` | Invalid mode format. |
| `50 0\n` (trailing) | `invalid\n` | Strtol checks `\0`. `parse()` handles trailing chars by failing. |
| `1` (missing arg) | `invalid\n` | Arg count check. |

**Contract Checks:**
*   Verify Mode 1 never produces a printed integer, always `"invalid"`.
*   Verify Value bounds `-99..=99` are enforced by the helper, not just CLI parsing (since verifier calls directly).
*   Verify `stdout` is empty if no output path is taken? No, it always prints something. Stderr is always empty.
