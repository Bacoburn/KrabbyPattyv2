## Rust interface

**Public Signature:**
```rust
pub fn str_concat_unterminated(value: i32, mode: u8) -> Option<i32>
```

**Call Sites:**
1.  **`main`**: Parses `argv[1..]`, calls `str_concat_unterminated`, and prints the result.
2.  **Kani/Verifier**: Calls `str_concat_unterminated` directly with arbitrary `i32` and `u8` inputs to verify safety and correctness invariants.

**Component Responsibilities:**
*   **Parsing**: Handled in `main`. Validates arguments against specific bounds (`-99..=99` for value, `0..=1` for mode).
*   **Validation**: Handled inside the helper function immediately upon entry. Rejects out-of-bounds inputs with `None`.
*   **Computation**: Constructing the byte sequence and determining length logic.
*   **Output**: Formatted print in `main`.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   If `argc != 3`, prints `invalid\n` to stdout, exits with status `0`.
*   Parses each argument as a base-10 integer.
    *   Allows optional leading `+` or `-`.
    *   Rejects if non-digit characters precede the number (except sign) or follow the number (excluding newline/terminator).
    *   Rejects if the parsed value is outside `[minimum, maximum]`.
        *   Value bounds: `-99` to `99`.
        *   Mode bounds: `0` to `1`.

**Helper Logic (`str_concat_unterminated`):**
*   **Valid Inputs**: Returns `Some(length)` where `length` is the string length of the constructed buffer.
    *   **Mode 0**: Prefix `ID\0\0\0\0`. Appends one digit byte. Total logical length: `3` (`I`, `D`, digit). Note: The C code uses `strlen` on a buffer that *does* have NULs in mode 0 because `label` is initialized with zeros. In Mode 1, `memset` overwrites the zeros with 'X', removing the terminator, making `strlen` UB. The Rust contract fixes this by defining the length explicitly.
    *   **Mode 1**: Prefix `IDXXXX`. Appends one digit byte. Total logical length: `7` (`I`, `D`, four `X`s, digit).
*   **Invalid Inputs (Helper Level)**: Returns `None` if:
    *   `value` is outside `-99..=99`.
    *   `mode` is not `0` or `1`.

**Output:**
*   **Success**: Prints the returned integer (`Option::unwrap_or`) followed by `\n`. Exit status `0`.
*   **Failure (Parsing)**: Prints `invalid\n`. Exit status `0`.
*   **Failure (Helper Validation)**: If helper returns `None`, prints `invalid\n`. Exit status `0`.
*   **Stderr**: Empty for all paths defined in the contract.

## Step-by-step implementation

1.  **Main Entry & Argument Count Check**:
    *   Get command line arguments via `std::env::args()`.
    *   Check if iterator length is exactly 3 (program name + 2 args). If not, print `invalid\n` and return/exit `0`.

2.  **Argument Parsing**:
    *   Take first arg string. Parse as `i32`:
        *   Must match pattern: `[+-]?[0-9]+`.
        *   No leading/trailing whitespace allowed (standard `parse()` handles this if trimmed, but contract implies strictness; use manual parsing or `str::parse` with care).
        *   Check bounds: `-99 <= value <= 99`. If fail, goto Step 5.
    *   Take second arg string. Parse as `u8` (or `i32` then cast):
        *   Must match pattern: `[0-9]+` (mode doesn't explicitly allow sign in C code check `*text != '+' && ...`, but `strtol` accepts signs. However, the parser checks `value < 0 || value > 1`. Since it's parsed into `int`, signs are allowed during parsing but rejected by bounds check).
        *   Check bounds: `0 <= mode <= 1`. If fail, goto Step 5.

3.  **Call Helper**:
    *   Call `str_concat_unterminated(value, mode)`.

4.  **Output Handling**:
    *   Match result:
        *   `Some(len)`: Print `{len}\n`.
        *   `None`: Print `invalid\n`.
    *   Exit with status `0`.

5.  **Helper Implementation (`str_concat_unterminated`)**:
    *   **Validation**:
        *   If `value < -99 || value > 99`, return `None`.
        *   If `mode != 0 && mode != 1`, return `None`.
    *   **Digit Calculation**:
        *   Compute absolute value: `let digit_val = value.abs();` (Note: `i32::abs()` is safe for `-99..=99`).
        *   Get last digit: `let d = digit_val % 10;`
        *   Convert to byte: `let byte_char = b'0' + (d as u8);`
    *   **Mode 0 Logic**:
        *   Start with buffer `b"ID"`.
        *   Push `byte_char`.
        *   Length is `3`. Return `Some(3)`.
    *   **Mode 1 Logic**:
        *   Start with buffer `b"IDXXXX"`.
        *   Push `byte_char`.
        *   Length is `7`. Return `Some(7)`.

**Pseudocode for Helper:**
```rust
pub fn str_concat_unterminated(value: i32, mode: u8) -> Option<i32> {
    if !(-99..=99).contains(&value) || !(mode == 0 || mode == 1) {
        return None;
    }

    let digit = (value.abs() % 10) as u8;
    let char_byte = b'0' + digit;

    match mode {
        0 => Some(3), // "ID" + digit. strlen("IDx") is 3.
        1 => Some(7), // "IDXXXX" + digit. strlen("IDXXXx") is 7.
        _ => None,     // Unreachable due to check above
    }
}
```
*Note: The contract explicitly defines the length for Mode 1 as 7, repairing the C UB. We do not actually need to construct the `Vec` if we only return the length, but if "Append one digit byte... Store the selected prefix as owned bytes" is interpreted strictly, we might build it. However, since the output is *only* the integer length, and the function signature returns `Option<i32>`, computing the length directly is safer and simpler. If vector construction is required for intermediate side-effects (none defined), use `Vec::push`.*

## Rust ownership and safety decisions

**Pointer/Allocation Mapping:**
*   **C `char label[6]`**: Stack allocated array. In Rust, represented by literals (`b"ID..."`) or small inline vectors. No explicit heap allocation needed for the length calculation.
*   **C `strcat` UB**: The C code uses `strcat` on a buffer where the terminator was overwritten in Mode 1. This reads past bounds if not careful, but here it relies on the fixed size. In Rust, we avoid this entirely by knowing the final length statically based on mode.
*   **Memory Safety**: No manual memory management. `i32` and `u8` are `Copy`. Strings are literals or short-lived temporaries.

**Ownership & Borrowing:**
*   Arguments to helper are passed by value (`i32`, `u8`).
*   No external mutable state is accessed.
*   Drop occurs automatically when function returns.

**Types & Traits:**
*   `std::env::args()`: Iterator yielding `String`.
*   `str::parse::<i32>()` and `str::parse::<u8>()`: Used for CLI parsing.
    *   *Constraint*: Must handle the "no whitespace" requirement strictly. `str::parse` ignores leading/trailing whitespace in some contexts or might accept it depending on implementation details of `FromStr`. The C code checks character by character. To match C exactly:
        ```rust
        fn parse_strict_int(s: &str, min: i32, max: i32) -> Option<i32> {
            if s.is_empty() { return None; }
            let mut chars = s.chars();
            let first = chars.next()?;
            let rest: String = chars.collect();
            
            if !(first == '+' || first == '-' || first.is_ascii_digit()) {
                return None;
            }
            // If it's a sign, the rest must be digits and not empty
            if (first == '+' || first == '-') && rest.is_empty() {
                return None;
            }
            
            // Check if remaining are all digits
            if !rest.chars().all(|c| c.is_ascii_digit()) {
                 return None;
            }
            
            match rest.parse::<i32>() {
                Ok(n) => {
                    let val = if first == '-' { -n } else { n }; // Note: '+' case handled as positive
                    if first == '+' { /* ensure positive sign is just + */ } 
                    // Actually, simpler approach matching C's strtol behavior closely:
                    // Use std::str::parse but verify no extra chars? 
                    // The C code checks `*end != '\0'`.
                    
                    // Let's stick to strict char-by-char or simple parse if it matches bounds.
                    // However, `strtol` in C allows leading whitespace? No, the C code rejects non-digits/non-signs immediately.
                    // So " 1" is invalid in C.
                    
                    // Safe Rust Implementation:
                    let val: i32 = match s.parse() {
                        Ok(v) => v,
                        Err(_) => return None,
                    };
                    
                    // Verify no trailing garbage if we used split? 
                    // Actually `str::parse` consumes the whole string. 
                    // But `parse` might fail on overflow.
                    
                    // Let's use a custom parser or check bounds after parse.
                    // C checks `end == text || *end != '\0'`.
                    // So "12a" is invalid. `i32::from_str("12a")` returns Err.
                    // So standard parse is sufficient for syntax.
                    
                    if val < min || val > max { return None; }
                    Some(val)
                },
                Err(_) => None,
            }
        }
        ```
*   **Overflow**: `value.abs()` on `i32::MIN` is UB in C/Rust. Since input is bounded to `-99..=99`, `value.abs()` is safe.

## Boundary cases and verification

**Test Cases:**
1.  **Valid Mode 0**: `5 0` -> `Some(3)` -> Print `3`.
    *   Branch: `mode == 0`.
2.  **Valid Mode 1**: `5 1` -> `Some(7)` -> Print `7`. (Repaired UB behavior).
    *   Branch: `mode == 1`.
3.  **Negative Value Mode 0**: `-5 0` -> `abs(-5)%10 = 5` -> `Some(3)` -> Print `3`.
4.  **Zero Value**: `0 0` -> `abs(0)%10 = 0` -> Digit '0' -> `Some(3)`.
5.  **Max Valid Value**: `99 1` -> `abs(99)%10 = 9` -> Digit '9' -> `Some(7)`.
6.  **Min Valid Value**: `-99 1` -> `abs(-99)%10 = 9` -> Digit '9' -> `Some(7)`.
7.  **Out of Bounds Value (High)**: `100 0` -> Helper returns `None` -> Print `invalid`.
8.  **Out of Bounds Value (Low)**: `-100 0` -> Helper returns `None` -> Print `invalid`.
9.  **Invalid Mode**: `5 2` -> Helper returns `None` -> Print `invalid`.
10. **Invalid Format (Non-digit)**: `a 0` -> Parser returns failure -> Print `invalid`.
11. **Trailing Garbage**: `5 0x` -> Parser fails on 'x' -> Print `invalid`.
12. **Empty Argument**: `` (empty string) -> Parser fails -> Print `invalid`.
13. **Sign Only**: `+ 0` -> Parser fails (no digits after sign) -> Print `invalid`.
14. **Wrong Arg Count**: `5` only -> `argc != 3` -> Print `invalid`.

**Properties to Verify:**
*   Helper returns `None` for all values `< -99` or `> 99`.
*   Helper returns `None` for all modes `!= 0` and `!= 1`.
*   Mode 0 always returns length 3.
*   Mode 1 always returns length 7.
*   CLI parser rejects inputs that C's `parse_arg` would reject (strict char checks).
