## Rust interface

The crate root must expose exactly one public helper and a `main` entry point.

**Public API:**
```rust
pub fn str_scan_set_unterminated(value: i32, mode: u8) -> Option<i32>
```

**Main Entry Point:**
*   Function: `fn main()` (standard library default).
*   Responsibilities:
    *   Access CLI arguments via `std::env::args`.
    *   Parse the two base-10 integers.
    *   Call `str_scan_set_unterminated`.
    *   Format output to stdout with a newline.

**Location of Logic:**
1.  **Parsing**: Inside `main` (before calling the helper). The contract explicitly requires validation limits `-99..=99` for value and `0, 1` for mode here or via rejection logic in the helper. The contract states: *"Inside the helper, reject values outside -99..=99 and modes other than 0 or 1 with None"*. This implies the helper is the canonical source of truth for valid domain, but `main` must also handle parsing errors (non-integer, overflow during parse) separately.
2.  **Computation**: Inside `str_scan_set_unterminated`.
3.  **Output**: Inside `main`.

## Observable behavior

**Input Consumption:**
*   Source: Command-line arguments (`argv[1]` and `argv[2]`).
*   Format: Base-10 integers, optional leading `+` or `-`, no whitespace allowed within the number string.
*   Constraints on `VALUE`: Must be in range `[-99, 99]`.
*   Constraints on `MODE`: Must be `0` or `1`.
*   EOF/Trailing Data: The C source uses `strtol` and checks `*end == '\0'`. This means trailing whitespace is **invalid**. Trailing characters after the number cause rejection.
*   Missing Arguments: If `argc != 3`, print `invalid`.

**Rejection Logic (Output "invalid\n"):**
*   Exit status: `0`.
*   Stderr: Empty.
*   Conditions:
    *   Wrong number of arguments.
    *   First argument fails integer parse or is outside `-99..=99`.
    *   Second argument fails integer parse or is not `0` or `1`.
    *   (Internal Helper Logic) If the helper receives out-of-bounds values, it returns `None`, which `main` maps to printing "invalid\n".

**Success Behavior:**
*   **Mode 0**: Prints `1\n`. Exit status `0`.
*   **Mode 1**: Prints `2\n`. Exit status `0`. (Contract specifies this as the "repaired result" for undefined behavior in C).

**Undefined Behavior Repair:**
*   In C, `mode == 1` creates an accept set `['A', 'B']` without a null terminator. `strspn` reads past the array bounds until it hits a null byte somewhere in memory. This is UB.
*   The contract mandates that for Mode 1, the Rust implementation must return `Some(2)`. This implies the logic should simulate a scenario where 'B' is accepted, and likely stops or behaves deterministically such that the result is 2. Looking at C `strspn`:
    *   `word` = "AB<digit>".
    *   If accept set was valid `['A', '\0']`, `strspn` returns 1 (stops at 'B').
    *   The contract says Mode 1 returns `2`. This suggests the repair assumes the accept set effectively includes 'B' and potentially stops before the digit? No, `strspn` continues as long as chars are in the set.
    *   Let's re-read carefully: *"Mode 0 returns Some(1). Mode 1 returns Some(2)."*
    *   If we assume the "repair" is simply hardcoding the expected safe result for this specific buggy branch defined by the contract, then:
        *   Mode 0 -> `Some(1)`
        *   Mode 1 -> `Some(2)`

**Note on C Logic vs Contract:**
The C code computes `strspn(word, accept)`.
`word` = "ABx" where x is `(char)('0' + abs(value) % 10)`.
If `mode=0`, `accept`="A\0". `strspn("ABx", "A")` -> 1. Matches contract.
If `mode=1`, `accept`="AB" (unterminated). UB. Contract repairs this to 2.

## Step-by-step implementation

1.  **Implement `main`**:
    *   Import `std::env`.
    *   Get arguments iterator: `let args: Vec<String> = env::args().collect();`.
    *   Check length: If `args.len() != 3`, print `"invalid\n"` and exit (0).
    *   Parse `VALUE`:
        *   Use `parse::<i32>()` on `args[1]`.
        *   If parse fails (`Err`), print `"invalid\n"` and exit.
        *   Let `raw_value` be the parsed `i32`.
    *   Parse `MODE`:
        *   Use `parse::<u8>()` on `args[2]`.
        *   If parse fails, print `"invalid\n"` and exit.
        *   Let `raw_mode` be the parsed `u8`.
    *   **Validation Check**:
        *   The contract says *"Inside the helper, reject values outside -99..=99... with None"*.
        *   It is cleaner to pass the raw parsed values to the helper and let it return `None` if they are out of bounds. This centralizes the domain logic.
    *   Call Helper:
        *   `let result = str_scan_set_unterminated(raw_value, raw_mode);`
    *   Output:
        *   If `result.is_none()`, print `"invalid\n"`.
        *   Else, print `"{:?}\n"` (or formatted integer) of the inner value.
        *   Exit with code 0.

2.  **Implement `str_scan_set_unterminated(value: i32, mode: u8) -> Option<i32>`**:
    *   **Precondition Checks**:
        *   If `value < -99` or `value > 99`, return `None`.
        *   If `mode != 0` and `mode != 1`, return `None`.
    *   **Logic for Mode 0**:
        *   The contract mandates returning `Some(1)`.
        *   (Optional Implementation Detail for Fidelity): One could implement the actual `strspn` logic on safe slices to verify this matches, but given the explicit contract output, hardcoding is acceptable if justified by "repaired behavior". However, to be faithful to the *algorithm* described:
            *   Define `word`: A byte slice representing "AB" + digit.
                *   Digit char: `b'0' + (value.unsigned_abs() % 10)`.
                *   `word = [b'A', b'B', digit]`.
            *   Define `accept`: Since mode is 0, it's terminated by `\0`.
                *   `accept = [b'A', b'\0']`.
            *   Compute length of initial segment of `word` containing only bytes from `accept`.
                *   'A' is in accept. Count = 1.
                *   'B' is NOT in accept (next is `\0`). Stop.
                *   Result = 1.
            *   Return `Some(1)`.
    *   **Logic for Mode 1 (Repaired)**:
        *   The contract mandates returning `Some(2)`.
        *   In C, this was UB because the accept set lacked `\0`.
        *   In Rust, we must not execute UB. We simulate the *intent* or follow the *contract's repaired output*.
        *   Implementation: Simply return `Some(2)`.
        *   *Alternative Strict Interpretation*: If we try to mimic "unterminated" behavior safely by assuming it scans further? No, that would be guessing memory. The contract explicitly fixes the output to 2.
    *   **Return**: `Option<i32>`.

## Rust ownership and safety decisions

**Pointers and Allocations in C:**
*   `accept[2]`: Stack-allocated char array. In Mode 1, it lacks a null terminator, causing `strspn` (which expects a null-terminated set) to read out of bounds.
*   `word[]`: Stack-allocated string literal. Safe.
*   `strspn(const char *s, const char *accept)`: Standard C library function.

**Rust Equivalents:**
*   We do not need raw pointers or unsafe blocks if we adhere to the contract's repaired outputs and use safe slices.
*   `word` is constructed as a `[u8; 3]` or `&[u8]`.
*   `accept` in Mode 0 is `[u8; 2] = [b'A', b'\0']`.
*   Since `strspn` logic for Mode 0 is deterministic and simple (checking first char 'A'), we can implement it via iteration or direct comparison without invoking complex slice algorithms if the result is hardcoded. However, for correctness demonstration:
    *   We can write a helper `count_matching_prefix(word: &[u8], accept_set: &[u8])` that stops at `\0` in the accept set.

**Ownership and Borrowing:**
*   `main` owns the `Vec<String>` from args.
*   It passes `i32` and `u8` (Copy types) to the helper.
*   The helper returns an `Option<i32>`.
*   No heap allocation is strictly required for the core logic if we hardcode results, but constructing byte slices is trivial and safe.

**Signed Conversions:**
*   `abs(value) % 10`: In C, `abs` takes `int` and returns `int`. `value` is guaranteed to be `-99..=99`.
*   Rust: `value.unsigned_abs()` (available on i32 in modern Rust) or manual `(if value < 0 { -value } else { value })`. Since range is small, overflow is not an issue for `i32` around -99/99.

## Boundary cases and verification

**Test Inputs:**
1.  **Valid Mode 0**: `50 0` -> `Some(1)` -> Output: `1\n`.
    *   Exercises: Valid parse, mode 0 branch, return 1.
2.  **Valid Mode 1**: `50 1` -> `Some(2)` -> Output: `2\n`.
    *   Exercises: Valid parse, mode 1 branch (repaired UB), return 2.
3.  **Boundary Value -99**: `-99 0` -> `Some(1)` -> Output: `1\n`.
    *   Exercises: Lower bound of value range.
4.  **Boundary Value 99**: `99 1` -> `Some(2)` -> Output: `2\n`.
    *   Exercises: Upper bound of value range.
5.  **Out of Bounds Value (Low)**: `-100 0` -> Helper returns `None` -> Output: `invalid\n`.
    *   Exercises: Validation check `< -99`.
6.  **Out of Bounds Value (High)**: `100 0` -> Helper returns `None` -> Output: `invalid\n`.
    *   Exercises: Validation check `> 99`.
7.  **Invalid Mode**: `50 2` -> Helper returns `None` -> Output: `invalid\n`.
    *   Exercises: Validation check `mode != 0 && mode != 1`.
8.  **Parse Error (Float)**: `50.5 0` -> Parse fails -> Output: `invalid\n`.
    *   Exercises: Integer parsing rejection.
9.  **Missing Arg**: `50` -> Arg count check fails -> Output: `invalid\n`.
10. **Trailing Whitespace**: `50 0 ` -> Args might be split or last arg empty depending on shell, but strictly `argv[2]` will be `"0 "`. `parse::<u8>()` on `"0 "` fails -> Output: `invalid\n`.
    *   Exercises: Strict integer parsing (no trailing chars allowed).

**Invariant to Check:**
*   The helper must never panic. It must return `None` for all invalid states defined in the contract.
*   The output format is strictly `{integer}\n` or `invalid\n`. No stderr output ever.
