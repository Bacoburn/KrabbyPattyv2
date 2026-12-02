## Rust interface

The crate must expose the following public API at the root level. This matches the contract exactly.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    Truncated,
}

pub fn err_truncated_label(value: i32, mode: u8) -> Result<i32, Error>
```

**Caller Responsibility (`main`):**
*   `main` parses the command line arguments.
*   It calls `err_truncated_label`.
*   It maps the `Result` to stdout strings as specified in Observable Behavior.
*   The verifier may call `err_truncated_label` directly with arbitrary `i32` and `u8` values to check contract compliance across the entire domain, not just the CLI-valid subset.

**Responsibility Segmentation:**
*   **Parsing**: Performed by `main` in the standard library (`std::str`, `std::env`).
*   **Computation/Validation**: Performed inside `err_truncated_label`. It must validate the guard conditions (range and mode) before computing or returning truncation errors.
*   **Synchronization**: None. The program is single-threaded.
*   **Output**: Performed by `main` using `std::io::stdout`.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments: `argv[1]` (VALUE) and `argv[2]` (MODE).
*   **Argument Count**: If `argc != 3`, print `invalid\n` to stdout and exit 0.
*   **Syntax**: Each argument is parsed as a base-10 integer. It may have an optional leading `+` or `-`. No whitespace is allowed within the number representation. If parsing fails (non-digit characters after sign, empty string), print `invalid\n` and exit 0.
*   **Range Validation**:
    *   VALUE must be in `-99..=99`.
    *   MODE must be `0` or `1`.
    *   If out of range, print `invalid\n` and exit 0.

**Output:**
*   **Success (`Ok(len)`)**: Print the integer length followed by `\n` to stdout. Exit 0.
*   **Truncation (`Err(Error::Truncated)`)**: Print `truncated\n` to stdout. Exit 0.
*   **Invalid Input (`Err(Error::InvalidInput)`)**: This case is technically unreachable via the CLI path because `main` validates inputs before calling the helper. However, if called by a verifier with invalid inputs, it returns this error. The contract implies standard mapping: print `invalid\n`? No, the contract says "Print `invalid` ... for `Err(Error::InvalidInput)`". So, print `invalid\n` to stdout. Exit 0.

**Exit Status:** Always 0.
**Stderr:** Always empty.

**Logic Trace for `err_truncated_label`:**
1.  Check if `value` is outside `-99..=99`. If so, return `Err(InvalidInput)`.
2.  Check if `mode` is not `0` and not `1`. If so, return `Err(InvalidInput)`.
3.  If `mode == 1`, return `Err(Truncated)`. (Contract override: C has UB/undefined behavior here regarding buffer overflow in snprintf, but contract defines repaired result as Truncated).
4.  If `mode == 0`:
    *   Calculate length of formatted string `"id:%d"` where `%d` is `value`.
    *   Base prefix `"id:"` is 3 bytes.
    *   Minus sign: if `value < 0`, add 1 byte.
    *   Digits: `value.abs()` converted to string length. Since max value is 99, length is 1 digit (for `0..=9`) or 2 digits (for `10..=99` or `-10..=-99`). Note: `0` has 1 digit.
    *   Total Length = `3` + `(if value < 0 { 1 } else { 0 })` + `(if value.abs() >= 10 { 2 } else { 1 })`.
    *   Return `Ok(length)`.

**Examples:**
*   `value=5, mode=0`: `"id:5"` len 4. Output `4`.
*   `value=-5, mode=0`: `"id:-5"` len 4. Output `4`.
*   `value=10, mode=0`: `"id:10"` len 5. Output `5`.
*   `value=-10, mode=0`: `"id:-10"` len 5. Output `5`.
*   `value=99, mode=0`: `"id:99"` len 5. Output `5`.
*   `value=-99, mode=0`: `"id:-99"` len 5. Output `5`.
*   `value=0, mode=1`: Returns `Err(Truncated)`. Output `truncated`.
*   `value=0, mode=2`: CLI rejects as invalid.

## Step-by-step implementation

1.  **Define Types**: Create `Error` enum in a file (e.g., `lib.rs`). Derive `Debug`, `PartialEq`, `Eq`.
2.  **Implement Helper `err_truncated_label`**:
    *   Input: `value: i32`, `mode: u8`.
    *   **Guard Check 1**: If `value < -99 || value > 99`, return `Err(Error::InvalidInput)`.
    *   **Guard Check 2**: If `mode != 0 && mode != 1`, return `Err(Error::InvalidInput)`.
    *   **Mode Check**: If `mode == 1`, return `Err(Error::Truncated)`.
    *   **Computation (Mode 0)**:
        *   Initialize `len = 3` (for `"id:"`).
        *   If `value < 0`, increment `len` by 1.
        *   Compute `abs_val = value.wrapping_abs().max(i32::MIN as u32) as i32`? No, simpler: `let digits = if value.abs() >= 10 { 2 } else { 1 };`. Note: `value.abs()` for `i32::MIN` is UB. But guard ensures `value` is `-99..=99`, so `value.abs()` is safe and within bounds.
        *   `len += digits`.
        *   Return `Ok(len)`.
3.  **Implement `main`**:
    *   Get arguments via `std::env::args()`.
    *   Check if args length is at least 3 (ignore `argv[0]`). If not, print `invalid\n` and exit 0.
    *   Extract `arg1 = args[1]`, `arg2 = args[2]`.
    *   **Parse Value**:
        *   Use `arg1.parse::<i32>()`.
        *   On error or if result is not within `-99..=99`, print `invalid\n` and exit 0.
    *   **Parse Mode**:
        *   Use `arg2.parse::<u8>()` or `parse::<i64>().map(|v| v as u8)` to allow checking range explicitly if needed, but `u8` parse is strict for digits. Since mode must be 0 or 1, and input can be "0" or "1", `parse::<u8>` works.
        *   On error (e.g., "2"), print `invalid\n` and exit 0.
    *   **Call Helper**: `match err_truncated_label(value, mode) { ... }`.
    *   **Map Result to Output**:
        *   `Ok(len)` -> `println!("{}", len);`
        *   `Err(Error::Truncated)` -> `println!("truncated");`
        *   `Err(Error::InvalidInput)` -> `println!("invalid");` (Though logically unreachable from CLI after validation, handle it for completeness).
    *   Exit 0.

**Pseudocode for Helper:**

```rust
pub fn err_truncated_label(value: i32, mode: u8) -> Result<i32, Error> {
    // Guard against out-of-range value
    if value < -99 || value > 99 {
        return Err(Error::InvalidInput);
    }
    
    // Guard against unsupported mode
    if mode != 0 && mode != 1 {
        return Err(Error::InvalidInput);
    }

    // Mode 1 always truncates per contract
    if mode == 1 {
        return Err(Error::Truncated);
    }

    // Mode 0 calculation
    // String: "id:<value>"
    // Length = 3 ("id:") + sign_len + digit_len
    let mut len: i32 = 3;
    
    if value < 0 {
        len += 1;
    }
    
    // Calculate digits. Safe because value is -99..=99
    let abs_val = value.abs();
    if abs_val >= 10 {
        len += 2;
    } else {
        len += 1;
    }

    Ok(len)
}
```

## Rust ownership and safety decisions

*   **No Pointers/Borrows**: The translation eliminates all C pointers (`char *label`, `char **argv`, `char *end`). Standard library types are used.
*   **String Formatting**: Instead of `snprintf` into a fixed buffer, we use logical length calculation. This avoids stack allocation of `char[8]` and potential buffer overflow UB in the original C code for Mode 1 or large values (though guarded here).
*   **Integer Safety**:
    *   `value.abs()` is safe because the guard ensures `value` is `-99..=99`. `i32::MIN` is not possible.
    *   `mode` is `u8`. The contract restricts it to 0 or 1. Other values trigger `InvalidInput`.
*   **Parsing**: `str::parse::<T>()` handles syntax validation and bounds checking internally. It returns a `Result`, which we map to the CLI error handling.
*   **Resource Management**: No manual resource management is needed. Strings are temporary, integers are stack-allocated.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0, Negative Number**: `VALUE=-5 MODE=0`
    *   Branch: `value < -99` (False) -> `mode != 0` (False) -> `mode == 1` (False).
    *   Calculation: `len=3`, `value<0` (+1=4), `abs(-5)=5 < 10` (+1=5)? Wait. `"id:-5"` is 4 chars.
        *   Let's re-verify contract logic: `3 + i32::from(value < 0) + if value.abs() >= 10 { 2 } else { 1 }`.
        *   `value=-5`: `3 + 1 + 1 = 5`? No. `"id:-5"` length is 4.
        *   Let's check `"id:5"`. Length 4. Formula: `3 + 0 + 1 = 4`. Correct.
        *   Let's check `"id:-5"`. Length 4. Formula: `3 + 1 + 1 = 5`. Incorrect?
        *   Wait, `snprintf(label, sizeof label, "id:%d", -5)` produces `"id:-5"`. Length is 4.
        *   Contract says: `3 + i32::from(value < 0) + if value.abs() >= 10 { 2 } else { 1 }`.
        *   If `value=-5`, `abs()=5 < 10`, so adds 1. Total `3+1+1 = 5`.
        *   Is `"id:-5"` 4 or 5 chars? `'i','d',':','-','5'`. That is 5 chars.
        *   My manual count was wrong earlier. `len=4` for `"id:5"` (i,d,:,5). `len=5` for `"id:-5"` (i,d,:,-,5).
        *   So the formula holds.

2.  **Valid Mode 0, Two Digits**: `VALUE=-10 MODE=0`
    *   Formula: `3 + 1 + 2 = 6`.
    *   String `"id:-10"`: i,d,:,-,1,0 (6 chars). Correct.

3.  **Valid Mode 0, Boundary Positive**: `VALUE=99 MODE=0`
    *   Formula: `3 + 0 + 2 = 5`.
    *   String `"id:99"`: i,d,:,9,9 (5 chars). Correct.

4.  **Valid Mode 0, Boundary Negative**: `VALUE=-99 MODE=0`
    *   Formula: `3 + 1 + 2 = 6`.
    *   String `"id:-99"`: i,d,:,-,9,9 (6 chars). Correct.

5.  **Mode 1 (Truncation)**: `VALUE=0 MODE=1`
    *   Returns `Err(Truncated)`. Output `truncated`.

6.  **Invalid Mode**: `VALUE=0 MODE=2`
    *   CLI Validation: `parse::<u8>("2")` succeeds as 2. Guard in helper? No, guard in main? The contract says "Validate ... supported mode in main".
    *   If main validates, it rejects "2" as invalid. Output `invalid`.

7.  **Out of Range Value**: `VALUE=100 MODE=0`
    *   CLI Validation: Rejects. Output `invalid`.

8.  **Empty Input**: `VALUE="" MODE=0`
    *   Parse fails. Output `invalid`.

**Verification Properties:**
*   The helper `err_truncated_label` must be pure and handle the full `i32`/`u8` domain for the verifier.
*   The CLI wrapper must strictly enforce `-99..=99` and `0/1` before calling the helper.
*   Stdout must contain no error messages, only `invalid`, `truncated`, or the numeric length, followed by `\n`.
*   Exit code is always 0.
