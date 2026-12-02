## Rust interface

The public API consists of a single helper function exposed at the crate root. The `main` function (or binary entry point) must call this helper to determine output, handling parsing and validation separately or within main depending on preference, but the logic for determining validity and computation belongs in the helper.

**Public Signature:**
```rust
pub fn fmt_precision_arg(value: i32, mode: u8) -> Option<usize>
```

**Call Sites:**
*   `main` parses the command-line arguments (`VALUE`, `MODE`) into `i32` and `u8`.
*   `main` calls `fmt_precision_arg(value, mode)`.
*   If the result is `Some(len)`, `main` prints a prefix of length `len` from `"rust"` followed by `\n`.
*   If the result is `None`, or if parsing fails, `main` prints `"invalid"` followed by `\n`.
*   Exit status is always `0`.

**Division of Labor:**
*   **Parsing**: Handled in `main` (using standard library). The helper assumes valid inputs are passed but rejects them internally per contract.
*   **Validation**: Inside `fmt_precision_arg` (rejects out-of-bounds `value` and invalid `mode`).
*   **Computation**: Inside `fmt_precision_arg` (`abs(value) % 5`).
*   **Output**: Handled in `main`.

## Observable behavior

**Input Consumption:**
*   The program expects exactly three arguments: `argv[0]` (program name), `argv[1]` (VALUE), and `argv[2]` (MODE).
*   If `argc != 3`, it prints `"invalid\n"` and exits 0.

**Argument Parsing (`argv[1]` and `argv[2]`):**
*   **Format**: Base-10 integer string.
*   **Prefix**: Optional `'+'` or `'-'`.
*   **Content**: Digits `'0'..'9'`.
*   **Suffix**: Must end immediately with `\0` (no trailing whitespace or characters).
*   **Limits**: 
    *   VALUE must be in `-99..=99`.
    *   MODE must be in `0..=1`.
*   **Error Handling**: If parsing fails (invalid format, out of range, extra characters), the program prints `"invalid\n"` and exits 0.

**Computation Logic (inside `fmt_precision_arg`):**
1.  **Pre-checks**: 
    *   If `value < -99` or `value > 99`, return `None`.
    *   If `mode != 0` and `mode != 1`, return `None`.
2.  **Calculation**:
    *   Compute `abs_value = value.abs()` (as `u32` or `i32` appropriately, ensuring no overflow on `INT_MIN` which isn't possible here given the -99 limit).
    *   Compute `length = abs_value % 5`. Note: Since `value` is in `-99..=99`, `abs(value)` is at most 99. `99 % 5` is valid.
3.  **Result**:
    *   If computation succeeds, return `Some(length as usize)`.

**Output:**
*   **Success (`Some(len)`)**: Print the first `len` characters of `"rust"`. 
    *   `len=0`: Prints `\n` (blank line).
    *   `len=1`: Prints `"r\n"`.
    *   `len=2`: Prints `"ru\n"`.
    *   `len=3`: Prints `"rus\n"`.
    *   `len=4`: Prints `"rust"[..4]` which is `"rust"`? No, `"rust".chars().take(4)` is `"rust"`. Wait, `abs(value) % 5`. Max value 99. `99 % 5 = 4`. The string "rust" has length 4. So `len` can be 0, 1, 2, 3, 4. 
    *   Correction: If `len` is 4, `"rust".chars().take(4)` yields all 4 characters.
*   **Failure (`None` or bad arg)**: Prints `"invalid\n"`.

**Exit Status:** Always `0`.
**stderr:** Always empty.

**Repaired Behavior for Mode 1:**
In C, `mode == 1` passes a `double` to `%.*s`, which is undefined behavior. The contract mandates that both modes use the same repaired logic: `abs(value) % 5`. Therefore, mode 1 does not trigger UB in the Rust implementation; it simply computes the length normally.

## Step-by-step implementation

1.  **Implement `fmt_precision_arg`**:
    *   **Input**: `value: i32`, `mode: u8`.
    *   **Validation**:
        *   Check if `value < -99` or `value > 99`. If true, return `None`.
        *   Check if `mode != 0` and `mode != 1`. If true, return `None`.
    *   **Computation**:
        *   Compute `abs_val: u32 = value.unsigned_abs()` (or `value.abs() as u32` since -99 is not `i32::MIN`).
        *   Compute `len: usize = abs_val % 5`.
    *   **Return**: `Some(len)`.

2.  **Implement `main` (CLI Entry Point)**:
    *   Access `std::env::args()`.
    *   Check if `.count() != 3`. If true, print `"invalid\n"` and exit(0).
    *   Extract `argv[1]` and `argv[2]`.
    *   Parse `argv[1]` into `i32`:
        *   Use `i32::from_str_radix` or `parse::<i32>()`.
        *   Verify the string contains only an optional sign followed by digits. The contract's C code uses `strtol` which allows leading whitespace? No, `parse_arg` explicitly checks `*text != '+' && *text != '-' && (*text < '0' || *text > '9')`. This means no leading whitespace is allowed. Standard `i32::from_str` typically ignores nothing (fails on whitespace). However, `strtol` in C skips leading whitespace. The C code *explicitly* checks the first char for sign/digit before calling `strtol`. So `argv[1]` must start with `+`, `-`, or digit. No spaces.
        *   If parsing fails (`Err`), print `"invalid\n"` and exit(0).
    *   Parse `argv[2]` into `u8`:
        *   Check if it's `"0"` or `"1"`. Since the C code limits 0-1, simple string comparison is faster and safer than full integer parse which might accept more digits if not carefully bounded. Or use `u8::from_str_radix` and check range 0..=1.
        *   If parsing fails or value not in 0..=1, print `"invalid\n"` and exit(0).
    *   Call `let result = fmt_precision_arg(parsed_value, parsed_mode);`.
    *   **Output**:
        *   If `result.is_some()`:
            *   Let `len = result.unwrap()`.
            *   Take the first `len` chars from `"rust"`. Note: `len` is at most 4. `"rust"` has exactly 4 chars.
            *   Print the slice.
        *   Else (`result.is_none()`):
            *   Print `"invalid\n"`.
    *   Exit with status 0.

3.  **Specifics for `main` parsing**:
    *   Do not use `unwrap()` on `args().nth(1)` etc. to handle `argc != 3` safely, or check length first.
    *   For `argv[1]`, ensure it matches the regex `^[+-]?[0-9]+$`. This mirrors the C logic: starts with sign/digit, ends after digits. If it doesn't match, return invalid.

## Rust ownership and safety decisions

*   **String Slicing**: The source string `"rust"` is a string literal (`&'static str`). We use `.chars().take(len)` or byte slicing `&"rust"[..len]` if `len` is in bytes. Since "rust" is ASCII, byte indices work for `0..=4`.
    *   **Safety**: `len` comes from `abs(value) % 5`. Max `value` is 99, so max `len` is 4. `"rust".len()` is 4. Slicing `[0..4]` is safe. Slicing `[0..0]` is safe (empty slice).
*   **Integer Conversion**: 
    *   `value.abs()` on `i32` is safe because the input is clamped to `-99..=99`. `i32::MIN` (which causes overflow) is not possible.
    *   Casting `u32` result to `usize` is safe on all modern platforms.
*   **Memory Management**: No heap allocations are strictly necessary for the core logic. Use `&str` and `Option<usize>`.
*   **Traits**: Need `std::num::ParseIntError` handling or match expressions. `std::fmt::Write` not needed, just `println!` or `eprintln!` (but stderr is empty per contract).

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Normal Case**:
    *   Input: `"5 0"`
    *   Logic: `value=5`, `mode=0`. `abs(5)%5 = 0`.
    *   Output: `\n` (blank line).
2.  **Max Positive Value**:
    *   Input: `"99 1"`
    *   Logic: `value=99`, `mode=1`. `abs(99)%5 = 4`.
    *   Output: `"rust\n"`.
3.  **Min Negative Value**:
    *   Input: `"-98 0"`
    *   Logic: `value=-98`, `mode=0`. `abs(-98)%5 = 3` (98%5=3).
    *   Output: `"rus\n"`.
4.  **Zero Value**:
    *   Input: `"0 1"`
    *   Logic: `value=0`, `mode=1`. `abs(0)%5 = 0`.
    *   Output: `\n` (blank line).
5.  **Invalid Mode**:
    *   Input: `"10 2"`
    *   Logic: `mode=2` rejected in helper or parse step? Contract says reject modes other than 0/1. If we parse to u8, 2 is valid u8 but invalid mode. Helper returns `None`.
    *   Output: `"invalid\n"`.
6.  **Out of Range Value**:
    *   Input: `"100 0"`
    *   Logic: `value=100` rejected in helper. Returns `None`.
    *   Output: `"invalid\n"`.
7.  **Non-Integer Input**:
    *   Input: `"abc 0"`
    *   Logic: Parse fails.
    *   Output: `"invalid\n"`.
8.  **Trailing Whitespace/Chars**:
    *   Input: `"5 0 "` (trailing space on argv[2]) -> Wait, `argv` args are split by shell spaces usually? No, the contract says "Read exactly two command-line arguments... no whitespace". If the input is passed as a single string `"5 0"` to a C parser, it might be different. But here we use `std::env::args()`. The arguments are separated by shell whitespace. So `argv[2]` would just be `"0"`. If the user passes `"5"` and nothing else, `argc != 3` catches it.
    *   Example: Input `"5.5 1"`. Parse of `5.5` fails for `i32`. Output `"invalid\n"`.

**Properties to Check:**
*   `fmt_precision_arg(-99, 0)` returns `Some(4)`. (Wait: `99 % 5 = 4`).
*   `fmt_precision_arg(-95, 1)` returns `Some(0)`. (`95 % 5 = 0`).
*   `fmt_precision_arg(100, 0)` returns `None`.
*   `fmt_precision_arg(-100, 0)` returns `None`.
*   `fmt_precision_arg(10, 2)` returns `None`.
*   Output for valid inputs is *never* `"invalid"`.
*   Output for invalid inputs is *always* `"invalid\n"` and exit 0.
