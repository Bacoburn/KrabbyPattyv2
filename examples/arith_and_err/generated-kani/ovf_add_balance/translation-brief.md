## Rust interface

```rust
pub fn ovf_add_balance(value: i32, mode: u8) -> Option<i32>
```

*   **Callers**: `main` (in the binary crate root) calls this helper. The Kani verifier may call it directly.
*   **Parsing/Validation**: Performed in `main` before calling the helper. It validates argument count, syntax, range `[-99, 99]` for value, and range `[0, 1]` for mode.
*   **Computation**: Inside `ovf_add_balance`. Uses `checked_add`.
*   **Output**: `main` prints the result or specific error strings (`"invalid"`, `"overflow"`) to stdout.

## Observable behavior

*   **Input**: Exactly two command-line arguments: `VALUE MODE`.
    *   `VALUE`: Base-10 integer, optional leading `+`/`-`, no whitespace inside. Range `-99..=99`.
    *   `MODE`: Base-10 integer, optional leading sign (though typically 0 or 1), no whitespace. Must be exactly 0 or 1.
    *   If `argc != 3`, parsing fails immediately.
    *   If any argument fails syntax (non-digit/non-sign start, non-terminating character, out of internal `long` range) or is outside its specific integer bounds (`[-99, 99]` for value, `[0, 1]` for mode), input is invalid.
*   **Failure/Malformed Input**: Print `invalid\n` to stdout. Exit status 0. Empty stderr.
*   **Valid Input - Helper Returns `None`** (Mode 1): Print `overflow\n` to stdout. Exit status 0. Empty stderr.
    *   This covers the "repaired" behavior for Mode 1, where C had undefined behavior due to signed overflow (`INT32_MAX + credit`).
*   **Valid Input - Helper Returns `Some(val)`** (Mode 0): Print `<val>\n` to stdout. Exit status 0. Empty stderr.
    *   Formula: `101 + value.abs()`. Since `value \in [-99, 99]`, `abs(value) \in [0, 99]`. Result \in `[101, 200]`. No overflow possible in `i32`.

## Step-by-step implementation

1.  **Implement Helper `ovf_add_balance`**:
    *   **Signature**: `pub fn ovf_add_balance(value: i32, mode: u8) -> Option<i32>`
    *   **Guard**: Check if `value` is outside `-99..=99` OR `mode` is not 0 or 1.
        *   Condition: `if !( -99..=99 ).contains(&value) || mode > 1 { return None; }`
    *   **Mode 1**: If `mode == 1`, return `None`. (Contract-defined repair for UB).
    *   **Mode 0**:
        *   Calculate `credit`: `let credit = value.unsigned_abs() as i32 + 1;` (Note: `value.abs()` can overflow if `value == i32::MIN`, but input is limited to `-99..=99`, so `abs` is safe. However, using `checked_add` is required by contract for the *balance* addition).
        *   Calculate `balance`: `100_i32`.
        *   Perform checked addition: `let result = balance.checked_add(credit);`
        *   Since `balance=100` and `credit \in [1, 100]`, `result \in [101, 200]`. This will never overflow `i32`. Return `Some(result)`.

2.  **Implement Parsing in `main`**:
    *   Check `std::env::args().count() != 3`. If so, print `"invalid\n"` and exit(0).
    *   Extract `argv[1]` and `argv[2]`.
    *   **Parse Value**:
        *   Use `i32::from_str_radix` or manual parsing. Given the C logic (`strtol`), we need to support optional leading sign.
        *   Rust: `let value: i32 = argv[1].parse().map_err(|_| "invalid")?;`
        *   Wait, standard parse handles signs and digits. We must then check bounds `-99..=99`.
        *   If parse fails OR bounds check fails -> print `"invalid\n"` and exit(0).
    *   **Parse Mode**:
        *   `let mode: u8 = argv[2].parse().map_err(|_| "invalid")?;` (Note: mode is `u8` in Rust, but input can be negative? C allows negative input to parse_arg but rejects if <0. So parsing as signed int first might be safer, then cast).
        *   Better: Parse as `i32` or `i64`. `let mode_raw: i32 = argv[2].parse().map_err(|_| "invalid")?;`
        *   Check bounds: `if !(0..=1).contains(&mode_raw) { print invalid; exit(0); }`
        *   Cast to `u8`: `let mode = mode_raw as u8;`

3.  **Call Helper and Output**:
    *   `match ovf_add_balance(value, mode) {`
        *   `Some(res) => println!("{}", res),`
        *   `None => println!("overflow"),` // Note: "invalid" is for bad input. "overflow" is for valid input returning None (Mode 1).
    *   Exit(0).

4.  **Refinement on "Invalid" vs "Overflow"**:
    *   The contract says: "For a valid argument pair whose helper returns `None`, print `overflow`".
    *   It also says: "Print `invalid` ... for malformed or out-of-range arguments."
    *   Therefore, the parsing guard in `main` must distinguish between syntactic/runtime parse failures (-> invalid) and successful parses that lead to helper returning `None` (-> overflow).

## Rust ownership and safety decisions

*   **No Heap/Pointers**: The program is stack-free regarding user data. `String` from `args()` owns the memory.
*   **Integer Safety**:
    *   `value.abs()` on `i32::MIN` is UB in C, but our input range `-99..=99` prevents this. Safe to use `abs()`. Alternatively `unsigned_abs()` and cast back is safer style.
    *   `checked_add` is mandatory per contract. Even though overflow won't happen for Mode 0 given the constraints, the code must use the method.
    *   Signed conversions: `mode_raw` (i32) to `mode` (u8). Safe because we checked `0..=1`.
*   **String Parsing**: Use `std::str::FromStr` for robust parsing. It handles optional signs and digits correctly, returning errors for leading/trailing whitespace or invalid chars, matching C's `strtol` behavior closely enough for this scope (C's `strtol` stops at first non-digit, Rust's parse requires the whole string to be consumed if using `parse()`. Wait: C allows trailing data? No, C checks `*end == '\0'`. So full string consumption is required. Rust's `parse()` does exactly this).

## Boundary cases and verification

*   **Value = -99**: `abs` is 99. `credit` 100. `balance` 100 + 100 = 200. Mode 0 -> `Some(200)`.
*   **Value = 99**: `abs` is 99. `credit` 100. `balance` 100 + 100 = 200. Mode 0 -> `Some(200)`.
*   **Value = -100**: Out of bounds `-99..=99`. Parser in main rejects? No, parse succeeds (-100). Range check fails. -> `"invalid"`.
*   **Mode = 0, Value = 0**: `credit` 1. `balance` 101. -> `Some(101)`.
*   **Mode = 1**: Any valid value (e.g., 0). Helper returns `None`. -> `"overflow"`.
*   **Value = +50**: Leading `+` is allowed by C code and standard parse.
*   **Value = -0**: Parses to 0. Range ok. Mode 0 -> `Some(101)`.
*   **Empty Args**: `argc != 3` or parse error. -> `"invalid"`.
*   **Non-numeric args**: Parse error. -> `"invalid"`.
*   **Mode = 2**: Valid parse, but `mode > 1` in guard. Helper returns `None`. -> Wait.
    *   Contract: "Return `None` for any value outside `-99..=99` or mode other than 0 or 1."
    *   But main validates mode `[0, 1]`. If main passes a valid `u8` (0 or 1) to helper, helper computes.
    *   If Kani calls helper with mode 2: Helper returns `None`. Main wouldn't call it with mode 2 because main restricts input.
    *   The verifier checks the helper independently.
*   **Overflow Repair**: Mode 1 in C is UB. Rust explicitly returns `None` -> prints `"overflow"`. This is the repaired behavior.
