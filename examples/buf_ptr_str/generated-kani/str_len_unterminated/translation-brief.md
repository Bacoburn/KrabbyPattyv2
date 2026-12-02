## Rust interface

The crate root must expose the following public function:

```rust
pub fn str_len_unterminated(value: i32, mode: u8) -> Option<i32>
```

**Call Sites:**
1.  `main`: Parses CLI arguments (`VALUE MODE`) and calls `str_len_unterminated`.
    *   On `Some(len)`: prints `<len>\n` to stdout, exits 0.
    *   On `None`: prints `invalid\n` to stdout, exits 0.
2.  **Kani/Verifier**: May call `str_len_unterminated` directly with any `i32` and `u8`. No I/O happens here.

**Responsibilities:**
*   **Parsing**: Handled in `main` (arg count, digit validation, range check).
*   **Computation**: Handled inside `str_len_unterminated`.
*   **Synchronization**: None required.
*   **Output**: Handled in `main`.

## Observable behavior

**Input Consumption:**
*   Expects exactly 3 command-line arguments (`argv[0]`, `argv[1]`, `argv[2]`).
*   `argv[1]` is `VALUE`: Base-10 integer, optional leading `+` or `-`. Range: `[-99, 99]`.
*   `argv[2]` is `MODE`: Base-10 integer. Value must be `0` or `1`.
*   Parsing rules (mirroring C `parse_arg`):
    *   First char must be `+`, `-`, or `'0'..='9'`.
    *   Must parse completely to end of string (`end == argv[i] || *end != '\0'` check in C becomes strict parsing in Rust).
    *   Must not overflow `i32` during parsing.
    *   Must be within bounds `[minimum, maximum]`.

**Output:**
*   **Success (Mode 0 or 1)**: Prints the integer result followed by `\n` to stdout. Exit status 0.
*   **Invalid Input**: Prints `invalid\n` to stdout. Exit status 0.
*   **Undefined Behavior Path (Mode 1 in C)**: The Rust implementation *replaces* the UB with a defined behavior.
    *   In Mode 1, C uses `strlen` on a buffer without a NUL terminator (UB).
    *   Contract Requirement: "Keep the three label bytes... and use `.len()`".
    *   Therefore, for Mode 1, the result is explicitly `3`.

**Stderr:** Always empty.

## Step-by-step implementation

1.  **Implement `str_len_unterminated`**:
    *   **Validation**:
        *   If `value < -99` or `value > 99`, return `None`.
        *   If `mode != 0 && mode != 1`, return `None`.
    *   **Computation**:
        *   Calculate digit: `let d = (value.abs() % 10) as u8;`
            *   Note: `value.abs()` for `i32::MIN` is unsafe/UB in C. However, the validation step ensures `value` is within `-99..=99`. `abs(-99)` fits in `i32`. Thus `value.abs()` is safe here given prior checks.
        *   Construct label: The contract says "Keep the three label bytes... and use `.len()`".
            *   Although the C code constructs a char array, the Rust helper's logic is defined by the output specification: "Both modes return 3".
            *   Strictly following the "repaired" instruction for Mode 1 and the general description for Mode 0 (which also returns 3 because the string `ID<digit>` has length 3):
            *   Return `Some(3)`.
    *   **Note on C Logic vs Rust Contract**: The C code computes `strlen` which depends on memory content. The Rust contract explicitly simplifies this to returning the logical length (3) for both modes, repairing the Mode 1 UB by defining it as 3.

2.  **Implement `main`**:
    *   Check `env::args().count() != 3`. If true, print `invalid\n`, return 0.
    *   Get `argv[1]` and `argv[2]` as strings.
    *   Parse `VALUE`:
        *   Use `str::parse::<i32>()`.
        *   Check for parse errors (`Err`). If error, print `invalid\n`, return 0.
        *   Check range: `if value < -99 || value > 99 { print invalid; return 0 }`.
    *   Parse `MODE`:
        *   Use `str::parse::<u8>()` or `i32` then cast/check.
        *   If parse error, print `invalid\n`, return 0.
        *   Check value: `if mode != 0 && mode != 1 { print invalid; return 0 }`.
    *   Call `str_len_unterminated(value, mode)`.
    *   Match result:
        *   `Some(len)` -> `println!("{}", len);`
        *   `None` -> `println!("invalid");`
    *   Return 0.

## Rust ownership and safety decisions

**C to Rust Mapping:**
*   **C Arrays**: `label[3]` and `terminated[4]` are local stack buffers.
*   **Rust Equivalent**: The Rust implementation does not need to allocate buffers or manage pointers because the logical result is constant (`3`) for valid inputs within range. This avoids the unsafe pointer dereference inherent in C's `strlen(label)` for Mode 1.
*   **`abs()` Safety**: In C, `abs(value)` for `INT_MIN` is UB. In Rust, `i32::abs()` returns `i32` but panics or wraps depending on context if overflow occurs? Actually, `i32::abs()` in safe Rust checks for `MIN`. It returns `MIN` (as unsigned converted) or panics? No, `i32::abs()` returns `i32`. If `value == i32::MIN`, `abs()` returns `i32::MIN` (negative) or panics?
    *   Correction: In standard library, `i32::abs()` is safe but for `MIN`, it returns `MIN` (since there is no positive equivalent). Wait, `std::i32::MAX + 1` cannot be represented as positive i32.
    *   However, our pre-check `value >= -99` prevents reaching `i32::MIN`. `abs(-99)` is `99`. Safe.

**Types and Traits:**
*   Use `std::str::FromStr` or `.parse()` for parsing.
*   Use `std::env::args()`.
*   No external crates.

**Bounds Checking:**
*   Range checks on `value` (`-99..=99`) are mandatory before any arithmetic involving `abs` if we were to construct the string, but since we return a constant 3, they are primarily validation checks for the "valid input" path of the helper.

## Boundary cases and verification

**Helper `str_len_unterminated(value, mode)`:**
*   `(99, 0)` -> `Some(3)` (Max valid value, Mode 0)
*   `(-99, 0)` -> `Some(3)` (Min valid value, Mode 0)
*   `(0, 1)` -> `Some(3)` (Zero value, Mode 1 Repaired)
*   `(100, 0)` -> `None` (Out of range)
*   `(-100, 0)` -> `None` (Out of range)
*   `(0, 2)` -> `None` (Invalid mode)
*   `(0, 255)` -> `None` (Invalid mode)
*   `(i32::MAX, 0)` -> `None` (Verifier extreme input, rejected by check)
*   `(i32::MIN, 0)` -> `None` (Verifier extreme input, rejected by check)

**CLI Input Cases:**
*   `"99 1"` -> Prints `3\n`, Exit 0.
*   `"-5 0"` -> Prints `3\n`, Exit 0.
*   `" 5 0"` -> Invalid (leading space fails `parse` or initial char check). Prints `invalid\n`.
*   `"5 0 "` -> Invalid (trailing whitespace fails strict parse). Prints `invalid\n`.
*   `"abc 0"` -> Invalid. Prints `invalid\n`.
*   `"5 2"` -> Invalid mode. Prints `invalid\n`.
*   `"100 0"` -> Invalid value range. Prints `invalid\n`.
*   Missing args (e.g., only `"5"`) -> Invalid argc. Prints `invalid\n`.
