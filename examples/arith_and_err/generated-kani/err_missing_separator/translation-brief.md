## Rust interface

**Public API (Crate Root):**

```rust
pub enum Error {
    InvalidInput,
    MissingSeparator,
}

pub fn err_missing_separator(value: i32, mode: u8) -> Result<i32, Error>
```

**Caller Responsibilities (`main` in `src/bin/...` or equivalent entry point):**
1.  **Parsing**: Read exactly two arguments from the command line (`argv[1]`, `argv[2]`). Parse as base-10 integers with optional leading signs (`+`/`-`).
2.  **Validation**: Pass parsed values to `err_missing_separator`. If parsing fails (bad syntax, out of bounds), handle immediately.
3.  **Dispatching Output based on Result**:
    *   `Ok(offset)`: Print `<offset>\n` to stdout.
    *   `Err(Error::InvalidInput)`: Print `invalid\n` to stdout.
    *   `Err(Error::MissingSeparator)`: Print `missing separator\n` to stdout.
4.  **Exit Status**: Always exit with status `0`. No data goes to stderr.

**Separation of Concerns:**
*   **Parsing/Validation**: Handled in `main` (CLI layer).
*   **Computation/Logic**: Encapsulated entirely within `err_missing_separator`.
*   **Output Formatting**: Handled in `main` based on the result enum.

## Observable behavior

**Input Consumption:**
*   **Source**: Command-line arguments (`argv[1]`, `argv[2]`).
*   **Format**: Base-10 integers. Optional leading `+` or `-`. No whitespace inside or around the number string within the argument token.
*   **Constraints**:
    *   Argument count must be exactly 3 (program name + 2 args). Fewer/more arguments → `invalid`.
    *   Arg 1 (`value`): Range `-99` to `99`. Out of range → `invalid`.
    *   Arg 2 (`mode`): Value `0` or `1`. Other values (e.g., `2`, `-1`) → `invalid`.

**Output Behavior:**
*   **Success Path**: Prints the computed integer offset followed by a newline. Example: `3\n`.
*   **Missing Separator Path**: Prints `missing separator` followed by a newline. Example: `missing separator\n`.
*   **Invalid Input Path**: Prints `invalid` followed by a newline. Example: `invalid\n`.

**Exit Codes:**
*   Always `0`, regardless of logical outcome (valid result, missing separator, or invalid input).

**Stderr:**
*   Empty. All error messages are logical outputs printed to stdout.

## Step-by-step implementation

1.  **Define Error Type**:
    *   Create `pub enum Error { InvalidInput, MissingSeparator }` deriving `Debug`, `PartialEq`, `Eq`.

2.  **Implement `err_missing_separator` Helper**:
    *   **Signature**: `pub fn err_missing_separator(value: i32, mode: u8) -> Result<i32, Error>`
    *   **Guard Checks (Order matters)**:
        1.  Check if `mode != 0 && mode != 1`. If true, return `Err(Error::InvalidInput)`.
        2.  Check if `value < -99 || value > 99`. If true, return `Err(Error::InvalidInput)`.
    *   **Logic Branching**:
        *   If `mode == 0`:
            *   Compute the "offset".
            *   Logic equivalent to C `compute()`:
                1.  Construct a conceptual string: `"a" + digit + separator + "b" + "\0"`.
                2.  Digit is the last decimal digit of `abs(value)`. In Rust: `(value.abs() % 10) as u8 + b'0'`.
                3.  Separator depends on `mode`. Here `mode` is 0, so separator is `':'`.
                4.  Find index of `':'`.
                5.  The C code does `find_colon(record) + 1`.
                6.  Since the string is always `"a[digit]:b\0"` for mode 0:
                    *   Index of `':'` is 2 (0-based: 'a'=0, digit=1, ':'=2).
                    *   Result is `2 + 1 = 3`.
            *   Return `Ok(3)`.
        *   If `mode == 1`:
            *   The C code constructs `"a[digit]-b\0"` because separator is `'-'`.
            *   It calls `find_colon` which returns `-1` (not found).
            *   C result: `-1 + 1 = 0`.
            *   **Contract Override**: The contract states that for `mode == 1`, we must return `Err(Error::MissingSeparator)`. We do **not** return `Ok(0)`.
            *   Return `Err(Error::MissingSeparator)`.

    *   *Note on Contract vs C*: The contract explicitly says "Turn the search result into a valid offset or `Error::MissingSeparator` before adding one." and "Mode 1 returns `Err(Error::MissingSeparator)`". Do not replicate the C calculation's final `+1` arithmetic for mode 1; instead, map the "miss" condition directly to the error enum as required by the contract.

3.  **Implement `main` (CLI Wrapper)**:
    *   Access `std::env::args()`.
    *   Check length is exactly 3. If not, print `"invalid\n"` and exit(0).
    *   Take `argv[1]` and `argv[2]`.
    *   Parse `value` from `argv[1]`:
        *   Use `i32::from_str_radix` or manual parsing. Given the C `parse_arg` logic (checks first char, then `strtol`), manual parsing or `str.parse::<i32>()` is sufficient if we ensure no trailing garbage. `str.parse()` handles leading signs and ignores nothing (fails on trailing non-ends). However, C's `parse_arg` rejects strings with non-digit characters after the sign if they aren't valid digits, but accepts `"+"`? No, C checks `*end != '\0'`. So `"+"` fails. Standard `i32::from_str` is stricter/safer and fits "base-10 integer with optional leading sign".
        *   If parse fails (syntax error or overflow), print `"invalid\n"` and exit(0).
    *   Parse `mode` from `argv[2]`:
        *   Parse as `u8` or `i32` first. Range is 0-1.
        *   If parse fails, print `"invalid\n"` and exit(0).
        *   If parsed value is not 0 or 1, print `"invalid\n"` and exit(0).
    *   Call `err_missing_separator(value, mode)`.
    *   Handle Result:
        *   `Ok(n)` → Print `"{n}\n"`.
        *   `Err(Error::InvalidInput)` → Print `"invalid\n"`.
        *   `Err(Error::MissingSeparator)` → Print `"missing separator\n"`.
    *   Exit with code 0.

## Rust ownership and safety decisions

**Types:**
*   `value`: `i32`. Matches C `int` and contract.
*   `mode`: `u8`. Matches contract constraint (0 or 1). Using `u8` prevents negative mode values from reaching the helper, though the helper also guards.
*   Strings: `String` or `&str` for CLI args. No mutable allocations needed for computation.

**Safety & Bounds:**
*   **Input Validation**: The contract requires checking `-99..=99` and `mode \in \{0, 1\}` inside the helper to satisfy Kani's full domain verification. This is an intentional redundancy for formal proof coverage, despite CLI also validating.
*   **Arithmetic**:
    *   `value.abs()`: Safe for `-99..=99`. Note: `i32::MIN.abs()` would overflow, but the guard prevents this.
    *   `% 10`: Modulo on positive `abs(value)` is safe.
    *   `(value.abs() % 10) as u8 + b'0'`: This creates a byte for the digit character '0'-'9'. It does not need to be stored in a string; we can hardcode the logic because the structure of the "record" is constant length and known format ("a[0-9]:b").
    *   **Optimization**: Since the string structure `"a[digit]:b"` always has `:` at index 2, the search for colon in Mode 0 is effectively a compile-time constant. The result is always `3`. We can simplify the helper to avoid runtime character construction/search if we prove equivalence, but to strictly follow "Trace branch order... Identify C routine counterpart", we should implement the logic conceptually or acknowledge the constant folding.
    *   *Decision*: For clarity and strict adherence to "Translate C source for algorithm", implement the char/digit generation. However, since `find_colon` in C is a simple linear scan of 5 bytes, and Rust's `str::find` is optimized, we can just construct the small string `"aX:b"` (where X is digit) and find `' '`.
    *   Actually, simpler: Construct the string.
        ```rust
        let digit = (value.abs() % 10) as u8 + b'0';
        let record = if mode == 0 {
            "aX:b" // X is digit. Wait, we can't put a variable in a static string literal easily without formatting.
        } else {
            "aX-b"
        };
        ```
        Formatting `"a{:01}b"`? No, `"a{}:b"`.
        `let record = format!("a{}:b", digit as char);` for mode 0.
        Then `record.find(':').map(|i| i + 1).unwrap_or(-1)`.

**Concurrency:**
*   None. Single-threaded.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0**: `VALUE=5 MODE=0`
    *   Input: `"5" "0"`
    *   Logic: Mode 0 -> Find colon in `"a5:b"`. Index 2. Result `3`.
    *   Output: `3\n`
    *   Branch: `mode == 0`, value within bounds.

2.  **Valid Mode 0 (Negative)**: `VALUE=-12 MODE=0`
    *   Input: `"-12" "0"`
    *   Logic: `abs(-12) % 10 = 2`. Digit `'2'`. Record `"a2:b"`. Colon at 2. Result `3`.
    *   Output: `3\n`
    *   Branch: Negative value handling.

3.  **Valid Mode 1**: `VALUE=5 MODE=1`
    *   Input: `"5" "1"`
    *   Logic: Mode 1 -> Contract requires `Err(MissingSeparator)`.
    *   Output: `missing separator\n`
    *   Branch: `mode == 1`.

4.  **Mode 0 (Boundary Value)**: `VALUE=99 MODE=0`
    *   Input: `"99" "0"`
    *   Logic: `abs(99)%10 = 9`. Record `"a9:b"`. Colon at 2. Result `3`.
    *   Output: `3\n`

5.  **Mode 0 (Boundary Value)**: `VALUE=-99 MODE=0`
    *   Input: `"-99" "0"`
    *   Logic: `abs(-99)%10 = 9`. Record `"a9:b"`. Colon at 2. Result `3`.
    *   Output: `3\n`

6.  **Invalid Value (Too High)**: `VALUE=100 MODE=0`
    *   Input: `"100" "0"`
    *   Logic: Helper guard fails (`value > 99`).
    *   Output: `invalid\n`

7.  **Invalid Value (Too Low)**: `VALUE=-100 MODE=0`
    *   Input: `"-100" "0"`
    *   Logic: Helper guard fails (`value < -99`).
    *   Output: `invalid\n`

8.  **Invalid Mode**: `VALUE=5 MODE=2`
    *   Input: `"5" "2"`
    *   Logic: Helper guard fails (`mode != 0 && mode != 1`).
    *   Output: `invalid\n`

9.  **Malformed Syntax**: `VALUE="abc" MODE=0`
    *   Input: `"abc" "0"`
    *   Logic: Parse fails in `main`.
    *   Output: `invalid\n`

10. **Truncated Input / Empty Arg**: `VALUE="" MODE=0`
    *   Input: `"" "0"`
    *   Logic: Parse fails.
    *   Output: `invalid\n`

11. **Leading Plus Sign**: `VALUE="+5" MODE=0`
    *   Input: `"+5" "0"`
    *   Logic: Parses to `5`. Valid.
    *   Output: `3\n`

12. **Kani Verification Scope**:
    *   The verifier calls `err_missing_separator` directly.
    *   Check: `value = i32::MAX`, `mode = 0`.
    *   Guard catches `value > 99`. Returns `Err(InvalidInput)`.
    *   Check: `value = 50`, `mode = 255`.
    *   Guard catches `mode != 1`. Returns `Err(InvalidInput)`.

**Invariants to Maintain:**
*   Output always ends with `\n`.
*   Exit status is always `0`.
*   Helper does not panic; returns Result.
*   Helper guards are applied before any logic dependent on value/mode correctness.
