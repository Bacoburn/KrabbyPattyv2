## Rust interface

The crate must expose the following at its root (`lib.rs` or `main.rs`):

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    BadSetting,
}

pub fn err_invalid_setting(value: i32, mode: u8) -> Result<i32, Error>
```

**Call Site Responsibilities:**
*   `main` (or the equivalent entry point function) must parse `stdin` or `argv`. Since the C code uses `argc/argv`, we assume CLI arguments (`std::env::args`).
*   `main` calls `err_invalid_setting`.
*   `err_invalid_setting` contains all validation logic (range checks, mode checks) and computation. It must be safe to call with any `i32` and `u8`.

## Observable behavior

**Input:**
*   Two command-line arguments: `VALUE MODE`.
*   `VALUE`: Base-10 integer, optional leading sign (`+` or `-`), no whitespace inside.
*   `MODE`: Base-10 integer, optional leading sign, no whitespace inside.
*   If argument count is not exactly 3 (program name + 2 args), or parsing fails for either arg: Print `invalid\n` to stdout, exit 0.
*   **Limits:** `VALUE` must be in `-99..=99`. `MODE` must be `0` or `1`.
    *   *Note:* The C code parses broadly and then checks ranges. The Rust contract requires checking `value` outside `-99..=99` as `InvalidInput`.

**Output:**
*   **Success (`Ok`):** Print the resulting integer followed by `\n` to stdout. Exit 0.
    *   Mode 0: `value + 6`.
*   **Error `BadSetting`:** Print `bad setting\n` to stdout. Exit 0.
    *   This occurs specifically when `mode == 1`.
*   **Error `InvalidInput`:** Print `invalid\n` to stdout. Exit 0.
    *   This occurs if the helper returns `Err(InvalidInput)`.
    *   *Clarification:* The contract says "Print `invalid` ... for `Err(Error::InvalidInput)`". However, `main` also prints `invalid` for CLI parsing failures. We must distinguish or map them. The contract implies the helper's error should trigger the print. Since both result in `invalid`, we can treat them uniformly at the print stage, but structurally separate them in code to satisfy the verifier's ability to call the helper directly.

**Exit Status:** Always 0 for all paths defined in the contract.
**Stderr:** Empty always.

## Step-by-step implementation

1.  **Implement `err_invalid_setting`**:
    *   **Signature**: `pub fn err_invalid_setting(value: i32, mode: u8) -> Result<i32, Error>`
    *   **Validation Order**:
        1.  Check `mode`. If `mode != 0` and `mode != 1`, return `Err(Error::InvalidInput)`. (Contract: "mode other than 0 or 1" is `InvalidInput`).
        2.  Check `value`. If `value < -99` or `value > 99`, return `Err(Error::InvalidInput)`. (Contract: "value outside `-99..=99`").
    *   **Computation**:
        *   If `mode == 0`: Calculate `result = value + 6`. Return `Ok(result)`.
            *   *Note on Overflow*: Since `value <= 99`, `value + 6` max is `105`, which fits in `i32` safely. No overflow check needed for standard arithmetic, but safe math (`wrapping_add` or checked) is acceptable if strict safety semantics are required. Standard `+` is fine here as it cannot overflow `i32`.
        *   If `mode == 1`: Return `Err(Error::BadSetting)`.
            *   *Contract Note*: The C code calculates `adjusted = value + 500` (via `try_adjust` failing and returning -1, but `compute` ignores the return of `try_adjust` in the provided snippet? Wait, let's look at C again).
            *   *C Analysis*:
                ```c
                static int try_adjust(int *reading, int delta) {
                    if (delta > 10 || delta < -10) return -1;
                    *reading += delta;
                    return 0;
                }
                static int32_t compute(int value, int mode) {
                    int adjusted = value;
                    try_adjust(&adjusted, mode == 0 ? 6 : 500); // delta is 500
                    return adjusted;
                }
                ```
            *   In C `try_adjust` returns `-1` for `delta=500`. The `compute` function **ignores** the return value of `try_adjust`. It just returns `adjusted` (which was not modified). So C returns `value` unchanged.
            *   However, the **Contract** explicitly states: "Propagate `Error::BadSetting` for the rejected adjustment of 500." and "Mode 1 returns `Err(Error::BadSetting)`."
            *   Therefore, we do **not** replicate the C bug (silent return of unchanged value). We follow the Contract's repaired behavior.

2.  **Implement `main`**:
    *   Retrieve arguments using `std::env::args()`.
    *   Check if `args.len() == 3`. If not, print `invalid\n` and exit 0.
    *   Parse `args[1]` as `i32`:
        *   Use `str.parse::<i32>()`.
        *   On parse error, print `invalid\n` and exit 0.
    *   Parse `args[2]` as `u8` (or `i64` first to check range):
        *   The contract says mode must be 0 or 1.
        *   Parse as `u8`. If parse fails (e.g., "2" is valid u8 but invalid mode), we handle it later.
        *   Actually, safer to parse as `i32` or `u64` first to validate syntax, then cast/check range.
        *   Let's parse `args[2]` as `u8` directly? "0" and "1" are valid. "2" parses to 2.
        *   Contract says: "mode other than 0 or 1" is `InvalidInput`.
        *   If `args[2]` fails to parse as a number, it's invalid syntax -> `invalid\n`.
    *   **Refined Parsing for Main**:
        *   Parse `value_str` -> `i32`. If fail, print `invalid\n`, exit 0.
        *   Parse `mode_str` -> `u8` (or `i64`). Let's use `i64` to avoid parsing errors for "255", then check range. Or just `u8` and if it parses to 2, it's a valid `u8` but invalid mode.
        *   Let's stick to the Contract's validation steps inside the helper to keep `main` clean? No, `main` must validate input format.
        *   Step: Parse `value` using `str.parse::<i32>()`. If err, print `invalid\n`, exit 0.
        *   Step: Parse `mode` using `str.parse::<u8>()`. If err (e.g., "abc"), print `invalid\n`, exit 0.
    *   Call `err_invalid_setting(value, mode)`.
    *   Match result:
        *   `Ok(n)` -> Print `{n}\n`.
        *   `Err(Error::BadSetting)` -> Print `bad setting\n`.
        *   `Err(Error::InvalidInput)` -> Print `invalid\n`.
    *   Exit 0.

## Rust ownership and safety decisions

*   **Values vs References**: The helper `err_invalid_setting` takes owned `i32` and `u8`. This is efficient and safe, avoiding borrows for simple integer types.
*   **Parsing**: Use `std::str::ParseIntError` handling. Avoid `unsafe` or raw pointer manipulation. The C code used `strtol` which allows overflow detection via `errno`, but Rust's `i32::from_str` panics on overflow in debug, returns `Err` in release? No, `parse::<i32>()` returns `Result<i32, ParseIntError>` and handles overflow by returning an error. This is safer than C's undefined behavior on signed overflow if we had it (but here inputs are bounded).
*   **Bounds Checking**: The contract requires explicit range checks inside the helper. `if value < -99 || value > 99` uses standard integer comparisons.
*   **Type Conversion**: `mode: u8` is sufficient for 0 and 1. If the input string was "255", it parses to `u8::MAX`. The helper will reject it as `InvalidInput`.

## Boundary cases and verification

**Representative Inputs & Branches:**

1.  **Valid Mode 0**:
    *   Input: `10 0`
    *   Helper Check: `mode == 0`, `value` in range.
    *   Computation: `10 + 6 = 16`.
    *   Output: `16\n`.

2.  **Valid Mode 0, Boundary Value**:
    *   Input: `99 0`
    *   Helper Check: `value == 99` (upper bound).
    *   Computation: `99 + 6 = 105`.
    *   Output: `105\n`.

3.  **Valid Mode 0, Lower Boundary**:
    *   Input: `-99 0`
    *   Helper Check: `value == -99` (lower bound).
    *   Computation: `-99 + 6 = -93`.
    *   Output: `-93\n`.

4.  **Invalid Mode (Mode 1)**:
    *   Input: `50 1`
    *   Helper Check: `mode == 1`.
    *   Action: Return `Err(BadSetting)`.
    *   Output: `bad setting\n`.

5.  **Invalid Mode (Mode 2)**:
    *   Input: `50 2`
    *   Helper Check: `mode != 0 && mode != 1`.
    *   Action: Return `Err(InvalidInput)`.
    *   Output: `invalid\n`.

6.  **Value Out of Range (High)**:
    *   Input: `100 0`
    *   Helper Check: `value > 99`.
    *   Action: Return `Err(InvalidInput)`.
    *   Output: `invalid\n`.

7.  **Value Out of Range (Low)**:
    *   Input: `-100 0`
    *   Helper Check: `value < -99`.
    *   Action: Return `Err(InvalidInput)`.
    *   Output: `invalid\n`.

8.  **Malformed Input (Non-integer)**:
    *   Input: `abc 0`
    *   Main Parse: Fails.
    *   Output: `invalid\n`.

9.  **Missing Arguments**:
    *   Input: `10`
    *   Arg Count Check: Fails.
    *   Output: `invalid\n`.

**Properties to Verify:**
*   The helper is independent of CLI parsing.
*   `err_invalid_setting(50, 1)` always returns `Err(BadSetting)`.
*   `err_invalid_setting(100, 0)` always returns `Err(InvalidInput)`.
*   No panic occurs during valid execution paths.
