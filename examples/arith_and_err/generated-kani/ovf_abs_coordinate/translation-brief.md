## Rust interface

**Public API:**
```rust
pub fn ovf_abs_coordinate(value: i32, mode: u8) -> Option<i32>
```

**Callers and Responsibilities:**
*   `main`: Calls `ovf_argoordinate` with parsed inputs. Handles all I/O (stdout), exit status management, and CLI argument validation.
*   `ovf_abs_coordinate`: Contains the core business logic. It owns the validation of `value` range (`-99..=99`) and `mode` validity (`0` or `1`). It returns `None` for invalid modes or signed overflow (specifically `i32::MIN`), though the CLI layer filters value ranges before calling this helper in most cases. The contract notes that Kani calls this directly over the full `i32/u8` domain, so internal range checks inside the helper are mandatory.

**Component Mapping:**
*   **Parsing/Validation:** Performed in `main` via `parse_arg` logic (manual digit/sign parsing or `str::parse` with bounds checks).
*   **Computation:** `ovf_abs_coordinate`.
*   **Synchronization:** None required (single-threaded, no shared state).
*   **Output:** `main` prints to stdout.

## Observable behavior

**Input Consumption:**
*   Source: Command-line arguments (`argv[1]`, `argv[2]`).
*   Format: Base-10 integers with optional leading `+` or `-`. No whitespace allowed within the number string. The string must end exactly at the null terminator (no trailing characters allowed after the number).
*   Limits:
    *   `VALUE`: Must be in range `[-99, 99]`.
    *   `MODE`: Must be `0` or `1`.

**Output Specification:**
*   **Success (`Some` result):** Print the integer value followed by `\n` to stdout. Exit code `0`.
*   **Valid Input, Overflow/Invalid Mode (`None` result):** Print `overflow\n` to stdout. Exit code `0`.
*   **Malformed/Out-of-range Input:** Print `invalid\n` to stdout. Exit code `0`.

**Error Cases:**
*   Wrong number of arguments (`argc != 3`).
*   `VALUE` outside `-99..=99`.
*   `MODE` not `0` or `1`.
*   Non-numeric characters in argument strings.
*   Trailing characters in argument strings (e.g., `"10a"`).
*   Empty argument strings.

**Stderr:** Always empty.

## Step-by-step implementation

1.  **Implement `main`:**
    *   Check `std::env::args()` count. If not exactly 3 arguments (excluding program name), print `"invalid\n"` and return `0`.
    *   Extract argument strings for index 1 (`value_str`) and index 2 (`mode_str`).

2.  **Implement Input Parsing in `main`:**
    *   Parse `VALUE`:
        *   Check if `value_str` is empty. If so, `invalid`.
        *   Validate syntax: Optional leading sign (`+` or `-`) followed by one or more digits `[0-9]`. No other characters allowed.
        *   Convert to `i32`. You may use `str::parse::<i32>()` but must verify the entire string was consumed. Alternatively, implement manual parsing to strictly match C's `parse_arg` behavior regarding leading zeros or specific edge cases if necessary (though standard parse usually suffices if bounds are checked).
        *   Check range: `-99 <= value <= 99`. If outside, `invalid`.
    *   Parse `MODE`:
        *   Check if `mode_str` is empty. If so, `invalid`.
        *   Validate syntax: Must be `"0"` or `"1"`. No leading signs allowed based on C's `parse_arg` which rejects `+1`? *Correction:* The C `parse_arg` allows `+` and `-`. However, the mode limits are `0` to `1`. So `"+1"` would parse to `1` (valid). `"-1"` would parse to `-1` (invalid range).
        *   Convert to `u8` (or `i32` then cast).
        *   Check range: `mode == 0 || mode == 1`. If not, `invalid`.

3.  **Implement `ovf_abs_coordinate` Helper:**
    *   **Preconditions/Validation:**
        *   The contract requires returning `None` for any value outside `-99..=99` or mode other than `0` or `1`.
        *   Check `if !(-99..=99).contains(&value) { return None; }`.
        *   Check `if mode != 0 && mode != 1 { return None; }`.
    *   **Computation:**
        *   If `mode == 1`: Return `None` immediately. This repairs the C UB path.
        *   If `mode == 0`: Compute absolute value safely.
            *   Use `value.checked_abs()`.
            *   Since `value` is in `-99..=99`, `checked_abs` will never return `None` (because `i32::MIN` is far outside this range). However, for correctness and contract compliance ("Use `checked_abs`"), use it.
            *   Return `Some(result)`.

4.  **Execute and Output:**
    *   Call `ovf_abs_coordinate(value, mode)`.
    *   Match the result:
        *   `Some(n)`: Print `n` with newline.
        *   `None`: Print `"overflow\n"`.
    *   Return exit code `0`.

## Rust ownership and safety decisions

*   **Input Data:** CLI arguments are owned by `std::env::args()`, which yields `String`s. No raw pointers or manual memory management needed.
*   **Parsing:** Use standard library parsing (`str::parse`) or manual iteration. Avoid `unsafe` blocks.
*   **Integer Types:** Use `i32` for values and modes to match C semantics exactly. The contract explicitly mentions `i32::MIN` handling.
*   **Overflow Handling:**
    *   In C, `-INT32_MIN` is UB.
    *   In Rust, `i32::abs()` on `i32::MIN` panics in debug mode and wraps/returns min in release.
    *   **Decision:** Must use `checked_abs()` as specified by the contract. This returns `None` if overflow occurs. Since we clamp input to `-99..=99` before calling `checked_abs`, overflow will technically never happen for valid inputs, but the logic path remains safe and correct for the verifier's full domain tests.
*   **Mode Validation:** The C code uses `int`. Rust `u8` is sufficient but contract signature uses `u8`. Internal checks must ensure `mode` is `0` or `1`.
*   **Error Representation:** Use `Option<i32>` for the result. `None` indicates both "invalid mode" and "overflow". The CLI distinguishes these outputs ("overflow" vs "invalid") only based on *input validity*. If input is valid but helper returns `None`, print "overflow".

## Boundary cases and verification

1.  **Normal Mode 0:**
    *   Input: `10 0` -> Output: `10\n`
    *   Input: `-10 0` -> Output: `10\n`
    *   Input: `0 0` -> Output: `0\n`
2.  **Mode 1 (Repair):**
    *   Input: `10 1` -> Output: `overflow\n`
    *   Input: `-10 1` -> Output: `overflow\n`
3.  **Boundary Values (-99, 99):**
    *   Input: `99 0` -> Output: `99\n`
    *   Input: `-99 0` -> Output: `99\n`
4.  **Out of Range Value:**
    *   Input: `100 0` -> Output: `invalid\n`
    *   Input: `-100 0` -> Output: `invalid\n`
    *   Input: `99 1` -> Output: `overflow\n` (Valid input, invalid mode per helper logic)
5.  **Out of Range Mode:**
    *   Input: `10 2` -> Output: `invalid\n`
    *   Input: `10 -1` -> Output: `invalid\n` (Assuming parse rejects or range check fails)
6.  **Malformed Input:**
    *   Input: `abc 0` -> Output: `invalid\n`
    *   Input: `10 0a` -> Output: `invalid\n` (Trailing char)
    *   Input: `` `0` (Empty string) -> Output: `invalid\n`
7.  **Argument Count:**
    *   Input: `10` (argc=2) -> Output: `invalid\n`
    *   Input: `10 0 extra` (argc=4) -> Output: `invalid\n`
8.  **Signed Minimum (Verifier Test):**
    *   Direct call to helper: `ovf_abs_coordinate(i32::MIN, 0)`
    *   Logic: Value `-2^31` is outside `-99..=99`. Helper returns `None`.
    *   CLI cannot trigger this directly due to range checks, but the harness verifies the helper returns `None`.
