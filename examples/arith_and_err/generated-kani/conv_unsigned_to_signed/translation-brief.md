## Rust interface

*   `pub fn conv_unsigned_to_signed(value: i32, mode: u8) -> Option<i32>`
    *   **Caller:** `main` (or direct verifier calls).
    *   **Responsibilities:** Input validation (`-99..=99`, mode `0|1`), computation logic, returning `Option<i32>`.

*   **Public Helper Behavior Mapping**:
    *   If `value` not in `-99..=99` or `mode` not in `0u8 | 1u8`: Return `None`.
    *   If `mode == 0`: Return `Some(value.abs())`.
    *   If `mode != 0`: Return `None`.

*   **Main Function**:
    *   Parses CLI arguments `VALUE` and `MODE`.
    *   Calls `conv_unsigned_to_signed`.
    *   Prints results to stdout.

## Observable behavior

**Input Handling:**
1.  **Argument Count:** Expects exactly 2 arguments (`argv[1]`, `argv[2]`). If `argc != 3`, print `"invalid\n"` and exit with status 0.
2.  **Parsing:** Both arguments are base-10 integers. Optional leading sign (`+` or `-`). No internal whitespace allowed. End-of-string must be immediate after digits (no trailing garbage).
3.  **Range Checks (CLI Level):**
    *   `VALUE`: Must be in `[-99, 99]`.
    *   `MODE`: Must be in `[0, 1]`.
    *   If parsing fails or values are out of range, print `"invalid\n"` and exit with status 0.

**Computation & Output:**
1.  **Success Case:** If helper returns `Some(val)`, print `val` followed by a newline (`"{val}\n"`).
2.  **Rejection Case:** If helper returns `None` (due to valid CLI inputs but invalid conversion logic), print `"invalid conversion\n"`.
3.  **Exit Status:** Always `0` for all successful parses and logical rejections. No stderr output ever.

**Specific Paths:**
*   `value = 5, mode = 0`: Output `5`.
*   `value = -5, mode = 0`: Output `5`.
*   `value = 0, mode = 0`: Output `0`.
*   `value = 99, mode = 0`: Output `99`.
*   `value = -99, mode = 0`: Output `99`.
*   `mode = 1`: Always `"invalid conversion\n"`, regardless of value.

## Step-by-step implementation

1.  **Implement `conv_unsigned_to_signed`**:
    *   **Args:** `value: i32`, `mode: u8`.
    *   **Guard Check:**
        ```rust
        if value < -99 || value > 99 || mode != 0 && mode != 1 {
            return None;
        }
        ```
    *   **Computation Branch:**
        ```rust
        if mode == 0 {
            // Use i32::abs. Note: abs(-2147483648) overflows, but guard prevents this range.
            Some(value.abs()) 
        } else {
            // Mode is not 0 (must be 1 due to guard), contract says return None.
            None
        }
        ```

2.  **Implement `main`**:
    *   **Check Arg Count:**
        ```rust
        if std::env::args().count() != 3 {
            println!("invalid");
            std::process::exit(0);
        }
        ```
        *Note: Using `std::env::args()` creates an iterator. Convert to slice or collect for safety, or access `argv` directly if using C-FFI style, but standard library approach is preferred:*
        ```rust
        let args: Vec<String> = std::env::args().collect();
        if args.len() != 3 { ... }
        ```

    *   **Parse Helper Function** (inline or local closure):
        *   Takes `&str`.
        *   Validate start char: `if !s.starts_with(['+', '-', '0'..'9']) { return None; }`
        *   Use `i64::from_str_radix(s, 10)` to parse fully.
        *   Check if entire string was consumed (already handled by `from_str_radix` returning error on extra chars if implemented strictly, or verify bounds manually). *Standard `parse()` handles full string consumption.*
        *   Cast to `i32` using `i32::try_from(val)`. If `Err`, return `None`.
        *   Apply CLI range limits: `-99..=99` for value, `0..=1` for mode.

    *   **Execution Flow**:
        ```rust
        let val_res = parse::<i32>(&args[1], -99, 99); // Helper to validate and convert
        let mode_res = parse::<u8>(&args[2], 0, 1);

        if val_res.is_none() || mode_res.is_none() {
            println!("invalid");
            std::process::exit(0);
        }

        let value = val_res.unwrap();
        let mode = mode_res.unwrap();

        match conv_unsigned_to_signed(value, mode) {
            Some(res) => println!("{}", res),
            None => println!("invalid conversion"),
        }
        ```

3.  **Verification of CLI Parsing Logic**:
    *   The C `parse_arg` uses `strtol`. It checks if `end == text` (no digits) and `*end != '\0'` (trailing garbage).
    *   In Rust, `s.parse::<i64>()` rejects trailing non-digit characters by default.
    *   Empty string or single `+`/`-` without digits will fail parse.

## Rust ownership and safety decisions

*   **Integers**: Use `i32` for values to match C `int`. Use `u8` for mode to match C `int` (small enough) and contract signature.
*   **Abs Calculation**: `value.abs()` on `i32` is safe here because the input is clamped to `[-99, 99]`, far from `i32::MIN`. No overflow risk.
*   **Parsing**: Use `std::str::FromStr` for robust parsing. It handles signs and digits correctly. Validate range *after* successful numeric conversion but before calling the helper if strict CLI separation is needed, though the contract implies the helper handles its own guard. The CLI should also enforce ranges to print "invalid" vs "invalid conversion".
    *   Order: Parse `String` -> `i64` -> check range -> cast to `i32`.
*   **Output**: Use `println!` for stdout. Do not use `eprintln!`.

## Boundary cases and verification

| Input (VALUE MODE) | Expected Output | Branch/Invariant Tested |
| :--- | :--- | :--- |
| `50 0` | `50` | Normal mode 0 path. |
| `-50 0` | `50` | Abs value computation. |
| `0 0` | `0` | Zero handling. |
| `99 0` | `99` | Upper bound CLI limit. |
| `-99 0` | `99` | Lower bound CLI limit. |
| `100 0` | `invalid` | CLI value out of range check. |
| `-100 0` | `invalid` | CLI value out of range check. |
| `50 1` | `invalid conversion` | Mode 1 path (logic rejection). |
| `50 2` | `invalid` | CLI mode out of range check. |
| `50 -1` | `invalid` | CLI mode negative check. |
| `abc 0` | `invalid` | Parse failure. |
| `50 abc` | `invalid` | Parse failure. |
| `50` | `invalid` | Arg count check. |
| `50 0 extra` | `invalid` | Arg count check. |
| `+50 0` | `50` | Leading plus sign parsing. |
| `-50 0` | `99` (Output is abs) | Signed input parsing + abs. |
