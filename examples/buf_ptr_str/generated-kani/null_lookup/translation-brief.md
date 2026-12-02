## Rust interface

The crate root must expose the following public helper:

```rust
pub fn null_lookup(value: i32, mode: u8) -> Option<i32>
```

**Usage in `main`:**
1.  Parse exactly two command-line arguments from `std::env::args()`.
2.  Validate parsing results (range and type).
3.  Call `null_lookup(value, mode)`.
4.  If the result is `None` or parsing failed, print `"invalid\n"` to stdout.
5.  If the result is `Some(score)`, print the integer representation followed by `"\n"`.
6.  Exit with status code 0 in all cases. Do not write to stderr.

## Observable behavior

**Input Consumption:**
*   Reads from command-line arguments (`argv[1]`, `argv[2]`).
*   **Arg 1 (`value`)**: Base-10 integer, optional leading `+` or `-`. Range constraint: `-99..=99`. No trailing whitespace allowed.
*   **Arg 2 (`mode`)**: Base-10 integer, optional leading `+` or `-`. Range constraint: `0..=1`. No trailing whitespace allowed.
*   **Argument Count**: Exactly 3 arguments expected (`argc == 3` in C, `args.count() == 3` in Rust including program name). If `argv.len() != 3`, it is invalid.

**Parsing Logic (Mirroring C `parse_arg`):**
*   First character must be `+`, `-`, or `'0'..'9'`.
*   Use `strtol` logic: parse until non-digit/end-of-string.
*   Check if the entire string was consumed (`end == text` failure in C).
*   Check bounds `minimum <= value <= maximum`.

**Output & Exit Status:**
*   **Success (Mode 0, Valid Input)**: Prints `value + 6` followed by newline. Exit 0.
*   **Repaired Success/Neutral (Mode 1, Valid Input)**: The C code has UB (`NULL->score`). The Rust contract mandates returning `None`. Print `"invalid\n"`. Exit 0.
*   **Invalid Input**: Prints `"invalid\n"`. Exit 0. This includes out-of-range values, wrong arg count, or non-numeric characters.

**Stderr:** Empty. Never write to stderr.

## Step-by-step implementation

1.  **Define the Record Type (Internal)**
    *   Create a private struct `Record` in a module or within `main.rs`.
    ```rust
    #[derive(Clone, Copy)]
    struct Record {
        score: i32,
    }
    ```

2.  **Implement `null_lookup`**
    *   **Signature**: `pub fn null_lookup(value: i32, mode: u8) -> Option<i32>`
    *   **Validation Check (Contract Requirement)**:
        *   Check if `value < -99 || value > 99`. If true, return `None`.
        *   Check if `mode != 0 && mode != 1`. If true, return `None`.
        *   *Note*: These checks must happen **before** any pointer-like simulation or record creation to satisfy the Kani verifier's requirement for handling full domains safely.
    *   **Logic Branching**:
        *   If `mode == 1`: Return `None` immediately. This repairs the UB path.
        *   If `mode == 0`:
            *   Construct a local `Record`: `let entry = Record { score: value + 6 };`
            *   Create a reference: `let match_opt: Option<&Record> = Some(&entry);`
            *   Map the score out safely: `return match_opt.map(|r| r.score);`
            *   Alternatively, directly return `Some(value + 6)` given the logic is trivial, but the contract asks to "Represent the lookup as `Option<&Record>`". To adhere strictly while remaining safe and simple:
                ```rust
                let entry = Record { score: value + 6 };
                // In real code, we might return the value directly. 
                // To simulate the "lookup" pattern without UB:
                if mode == 0 {
                    Some(entry.score)
                } else {
                    None
                }
                ```
            *   *Refinement for "Contract Compliance"*: The contract says "Represent the lookup as `Option<&Record>` and map the score out". In a standalone binary without complex data structures, creating a temporary reference is technically safe but redundant. However, to demonstrate the pattern:
                ```rust
                if mode == 0 {
                    let entry = Record { score: value + 6 };
                    let record_ref: &Record = &entry;
                    Some(record_ref.score)
                } else {
                    None
                }
                ```

3.  **Implement `main`**
    *   Import `std::env`.
    *   Get arguments: `let args: Vec<String> = env::args().collect();`
    *   Check length: `if args.len() != 3 { println!("invalid"); return; }`
    *   **Parse Helper**: Create a helper function or inline logic for `parse_arg`.
        ```rust
        fn parse_int(s: &str, min: i32, max: i32) -> Option<i32> {
            if s.is_empty() { return None; }
            let first = s.chars().next().unwrap();
            if !(first == '+' || first == '-' || (first >= '0' && first <= '9')) {
                return None;
            }
            
            // Use i32::from_str or manual parsing. 
            // Rust's str::parse handles +/-. 
            match s.parse::<i32>() {
                Ok(val) if val >= min && val <= max => Some(val),
                _ => None,
            }
        }
        ```
    *   Parse `value`: `let value = parse_int(&args[1], -99, 99)?;` (Use Option chaining or explicit if/else)
    *   Parse `mode`: `let mode_u8 = parse_int(&args[2], 0, 1).map(|v| v as u8)?;`
    *   If either parses to `None`, print `"invalid"`.
    *   Call `null_lookup(value, mode_u8)`.
    *   Handle result:
        ```rust
        match null_lookup(value, mode_u8) {
            Some(score) => println!("{}", score),
            None => println!("invalid"),
        }
        ```

4.  **Execution Flow**
    *   The program exits with code 0 regardless of success or failure output.

## Rust ownership and safety decisions

**C Pointer/Allocation Analysis:**
*   C uses a stack-allocated `struct record entry`. It is not heap-allocated.
*   C uses a pointer `match` which points to `&entry` (stack) or `NULL`.
*   The bug is dereferencing `NULL`.

**Rust Safety Translation:**
*   **Ownership**: The `Record` struct is small and implements `Copy`. It lives on the stack inside the function scope.
*   **Borrowing**: In mode 0, we take a reference `&entry`. This reference has a lifetime tied to the function frame. Since we immediately map it to an `i32` (scalar), the reference does not escape the function. No 'static or complex lifetime annotations are needed for the return type `Option<i32>`.
*   **Missing State Representation**: The C code uses `NULL` pointer to indicate a missing record. In Rust, we use `Option<T>` and specifically `None` to represent this state. This is the "repaired" behavior.
*   **Type Imports**: `std::env`, `std::option::Option`.

**Bounds and Conversions:**
*   Input string parsing must strictly validate ranges `-99..=99` and `0..=1` *after* numeric conversion.
*   `mode` is `u8` in the signature. Parsing returns `i32`, which is cast to `u8`. Since we check `0 <= mode <= 1` before casting, the cast is safe.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0 (Minimal Value)**:
    *   Input: `-99 0`
    *   Expected Output: `-93` (`-99 + 6`)
    *   Branch: `mode == 0`, value in range, score computation.

2.  **Valid Mode 0 (Max Value)**:
    *   Input: `99 0`
    *   Expected Output: `105` (`99 + 6`)
    *   Branch: `mode == 0`, value in range, no overflow (i32 max is 2B+).

3.  **Valid Mode 1 (Repaired UB)**:
    *   Input: `50 1`
    *   Expected Output: `invalid`
    *   Branch: `mode == 1`, returns `None`.

4.  **Boundary Value Mode**:
    *   Input: `0 1`
    *   Expected Output: `invalid`

5.  **Invalid Argument Count**:
    *   Input: `50` (only 2 args total)
    *   Expected Output: `invalid`

6.  **Out of Range Value**:
    *   Input: `100 0`
    *   Expected Output: `invalid`
    *   Check: `value > 99`.

7.  **Invalid Mode Range**:
    *   Input: `50 2`
    *   Expected Output: `invalid`
    *   Check: `mode > 1`.

8.  **Non-Numeric Input**:
    *   Input: `abc 0`
    *   Expected Output: `invalid`

9.  **Leading Plus Sign**:
    *   Input: `+50 0`
    *   Expected Output: `56`
    *   Check: Parsing allows `+`.

10. **Trailing Whitespace (if any)**:
    *   C `strtol` logic with `*end != '\0'` rejects trailing whitespace.
    *   Input: `50 0 ` (space at end of mode)
    *   Expected Output: `invalid`
    *   Rust `parse::<i32>()` typically ignores leading/trailing whitespace? **No**, `str::parse` on `"0 "` might succeed depending on locale/impl, but standard Rust `str::parse` does **not** ignore trailing whitespace for integers. It returns an error. This matches C's `*end != '\0'` check.

**Verification Properties:**
*   Ensure `null_lookup(-100, 0)` returns `None`.
*   Ensure `null_lookup(0, 2)` returns `None`.
*   Ensure `null_lookup(0, 0)` returns `Some(6)`.
*   Ensure no panics occur on any input.
