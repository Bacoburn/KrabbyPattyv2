## Rust interface

The following must be implemented at the crate root (`lib.rs` or `main.rs` depending on project structure, but exposed publicly):

```rust
pub fn div_zero_average(value: i32, mode: u8) -> Option<i32>
```

**Caller Responsibility:**
*   `main()` (or equivalent CLI entry point) is responsible for:
    1.  Parsing command-line arguments (`argv[1]`, `argv[2]`) into `i32` and `u8`.
    2.  Validating that exactly two arguments are provided.
    3.  Checking that the parsed `value` is in `-99..=99`.
    4.  Checking that the parsed `mode` is `0` or `1`.
    5.  Calling `div_zero_average(value, mode)`.
    6.  Formatting output based on the `Option<i32>` return value:
        *   `Some(n)` -> Print `<n>\n` to stdout.
        *   `None` (due to invalid inputs/args handled by main? No, contract says helper returns None for mode 1) -> Print `division error\n` to stdout.
        *   Input validation failure -> Print `invalid\n` to stdout.
    7.  Exiting with status `0`.

**Helper Responsibilities (`div_zero_average`):**
*   Accepts raw `i32` and `u8`.
*   Performs internal bounds checking for the contract-defined "valid" domain:
    *   If `value` is outside `-99..=99`, return `None`.
    *   If `mode` is not `0` or `1`, return `None`.
*   Computes the result using `checked_div` if applicable.
*   Returns `Some(result)` or `None`.

## Observable behavior

**Input Consumption:**
*   The program expects exactly 2 command-line arguments: `VALUE MODE`.
*   No stdin consumption, no raw bytes processing from files.
*   Arguments are base-10 integers.
    *   Optional leading sign (`+` or `-`).
    *   No whitespace before/after digits (except for standard argv separation).
    *   No trailing characters allowed after the number (checked via `strtol` end pointer in C, must be replicated by parsing logic).

**Parsing and Validation (in main):**
*   **Argument Count:** Must be exactly 3 (`argc == 3` in C, index 0 is program name). If not, print `invalid\n` and exit 0.
*   **Syntax:** Each argument must parse as a valid integer with no residual characters. Leading `+` or `-` is allowed. Digits only otherwise.
*   **Value Range (value arg):** Must be within `-99..=99` inclusive.
*   **Mode Range (mode arg):** Must be `0` or `1`.

**Output Rules (stdout, exit 0):**
1.  **Valid Args + Valid Internal State:** Calls `div_zero_average`.
    *   If `Some(n)`: Print `<n>\n`.
    *   If `None` (specifically Mode 1): Print `division error\n`.
2.  **Invalid Args (count, syntax, range):** Print `invalid\n`.
3.  **Empty/Tuncated Input:** Handled by argument count check or parse failure -> `invalid\n`.

**Exit Status:**
*   Always `0` for all paths (success, invalid input, division error).
*   **stderr:** Must remain empty. Do not log warnings or errors to stderr.

## Step-by-step implementation

### 1. Argument Parsing and Validation (`main`)

1.  Check `args.len() == 3`. If false, print `invalid\n` and exit.
2.  Extract `args[1]` (value string) and `args[2]` (mode string).
3.  **Parse Value:**
    *   Implement a helper or use `i32::from_str` with custom validation to match C's `parse_arg`:
        *   Check if first char is `+`, `-`, or digit (`'0'..='9'`). If not, return parse failure.
        *   Use `i32::from_str_radix(s, 10)`? No, standard `from_str` allows more whitespace/traits. Better to replicate C's strictness:
            *   Use `strtol` equivalent logic: iterate chars, build number, check for overflow during build or use `checked_mul/add`.
            *   Actually, `i32::from_str` is safer but we need to ensure no trailing content? `from_str` ignores trailing? No, it fails if there's garbage. It parses until non-digit (except sign). Wait, `i32::from_str("123a")` returns Err. So standard parse is okay for syntax *if* we assume no whitespace inside the arg.
            *   **Crucial Detail:** C's `parse_arg` checks `*text != '+' && ...` then `strtol`. It allows leading sign. It rejects non-digits at start unless sign. It ensures `end == text` is false (parsed something) and `*end == '\0'` (no trailing junk).
            *   Rust equivalent:
                ```rust
                fn parse_strict_int(s: &str) -> Option<i32> {
                    if s.is_empty() { return None; }
                    let chars: Vec<char> = s.chars().collect();
                    let start_idx = if chars[0] == '+' || chars[0] == '-' { 1 } else { 0 };
                    if start_idx == chars.len() && chars[0] != '\0' { /* just sign */ return None; } // C strtol on "+" returns 0? No, end==text. Wait.
                    // Actually C code: if *text is not digit/sign, returns 0 (failure).
                    // If it is sign, strtol tries to parse rest. If rest empty, end==text+1, *end!='\0'? No *end is \0. But value is 0 or sign-only? 
                    // Let's stick to standard library behavior which is robust:
                    if s.parse::<i32>().is_err() { return None; }
                    
                    // Additional check: C rejects "1a". std::str::FromStr for i32 also rejects "1a".
                    // C rejects "+". std::str::FromStr accepts "+"? No, it returns error. 
                    // So standard parse is sufficient for syntax *if* we don't have whitespace issues.
                    // But we must ensure the string doesn't contain internal spaces which from_str might handle differently depending on locale? No, i32::from_str is strict ASCII digits.
                    
                    Some(s.parse::<i32>().unwrap()) 
                }
                ```
    *   Wait, the contract says "optional leading sign and no whitespace". Standard `i32::from_str` handles this perfectly.
    *   Check if parsing failed. If so, print `invalid\n` and exit.
    *   Let `value` be the parsed result.
4.  **Check Value Range:**
    *   If `value < -99 || value > 99`, print `invalid\n` and exit.
5.  **Parse Mode:**
    *   Similar parse step for `args[2]`.
    *   Check if parsing failed. If so, print `invalid\n` and exit.
    *   Let `mode_u8` be the parsed result (cast to u8).
6.  **Check Mode Range:**
    *   If `mode_u8 != 0 && mode_u8 != 1`, print `invalid\n` and exit.

### 2. Computation (`div_zero_average`)

Implement the helper function:

```rust
pub fn div_zero_average(value: i32, mode: u8) -> Option<i32> {
    // 1. Validate inputs per contract
    if !(-99..=99).contains(&value) {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    // 2. Execute logic based on mode
    match mode {
        0 => {
            // Mode 0: (value + 5) / 3
            let total = value.checked_add(5)?; // Use checked_add to detect overflow, though -99+5 is safe in i32.
            
            // Contract requires using checked_div
            total.checked_div(3)
        }
        1 => {
            // Mode 1: Repair for undefined behavior (div by zero in C)
            None
        }
        _ => {
            // Should be unreachable due to early check, but for exhaustiveness:
            None
        }
    }
}
```

*Note on `checked_add`:* While `-99..=99` cannot overflow `i32` when adding 5, the contract explicitly says "Use `checked_div` after deriving the sample count and total." It doesn't strictly mandate `checked_add`, but using it is safer practice. The key requirement is `checked_div`.

### 3. Output Formatting

1.  Call `div_zero_average(value, mode)`.
2.  Match on result:
    *   `Some(res)` -> `println!("{}", res);`
    *   `None` -> `println!("division error");`
    *   *(Note: Input validation failures are already handled and exited earlier)*

## Rust ownership and safety decisions

*   **No Pointers/Borrows:** This program does not require manual memory management. Use `String`/`&str` for argument handling.
*   **Standard Library Only:** No external crates.
*   **Overflow Handling:**
    *   Value range `-99..=99` is small. `value + 5` fits in `i32`.
    *   However, the contract requires `checked_div`. We must ensure we don't use standard `/` operator for the final division to strictly adhere to the "Use `checked_div`" instruction, even if `count=3` cannot be zero.
    *   For Mode 1, we return `None` directly, avoiding any division operation entirely. This repairs the C UB (dividing by 0).
*   **Signed Conversions:**
    *   `argv` indices are `usize`.
    *   Parsed modes are `u8` or `i32`. Ensure consistent types. The helper takes `u8` for mode.
*   **Error Representation:**
    *   Invalid CLI input: Exit 0, print "invalid". (Don't return Option from main, just exit).
    *   Invalid Logic/UB Repair: Return `None` from helper. Main prints "division error".
*   **Trait Imports:**
    *   `std::env::args`
    *   `std::process::exit`
    *   `std::str::FromStr` (if used) or manual parsing logic.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0, Positive Value:**
    *   Input: `10 0`
    *   Logic: `(10 + 5) / 3 = 15 / 3 = 5`
    *   Output: `5\n`
2.  **Valid Mode 0, Negative Value:**
    *   Input: `-10 0`
    *   Logic: `(-10 + 5) / 3 = -5 / 3 = -1` (Integer division truncates toward zero in Rust? Yes. C also truncates toward zero for signed integers).
    *   Output: `-1\n`
3.  **Valid Mode 0, Edge Value 99:**
    *   Input: `99 0`
    *   Logic: `(99 + 5) / 3 = 104 / 3 = 34`
    *   Output: `34\n`
4.  **Valid Mode 0, Edge Value -99:**
    *   Input: `-99 0`
    *   Logic: `(-99 + 5) / 3 = -94 / 3 = -31`
    *   Output: `-31\n`
5.  **Valid Mode 1 (UB Repair):**
    *   Input: `10 1`
    *   Logic: Helper returns `None`.
    *   Output: `division error\n`
6.  **Invalid Value (Out of Range):**
    *   Input: `100 0`
    *   Output: `invalid\n`
7.  **Invalid Mode:**
    *   Input: `10 2`
    *   Output: `invalid\n`
8.  **Missing Arguments:**
    *   Input: `10`
    *   Output: `invalid\n`
9.  **Syntax Error:**
    *   Input: `1a 0`
    *   Output: `invalid\n`
10. **Trailing Content in Arg:**
    *   Input: `10 0x` (if parser allows hex, but contract says base-10) -> Assume `strtol` with base 10 rejects 'x'. Rust `parse` rejects 'x' for int.
    *   Output: `invalid\n`

**Properties to Verify:**
*   Helper returns `None` for Mode 1 regardless of value.
*   Helper returns `None` if value is `-99` or `99`? No, those are valid bounds. If value was outside `-99..=99`, it returns `None`.
*   Output always ends with `\n`.
*   Exit status is always 0.
*   Stderr is empty.
