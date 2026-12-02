## Rust interface

The crate root must expose exactly one public function:

```rust
pub fn oob_record_stride(value: i32, mode: u8) -> Option<i32>
```

**Caller Responsibilities:**
*   `main` is responsible for parsing command-line arguments (`VALUE`, `MODE`).
*   `main` calls `oob_record_stride`.
*   If the result is `Some(val)`, print `val` followed by a newline.
*   If the result is `None`, print `invalid` followed by a newline.
*   Exit with status 0 in all cases (success, invalid args, or computed `None`).

**Internal Division of Labor:**
*   **Parsing:** Occurs in `main` before calling the helper. Use `i32::from_str_radix` or similar robust parsing that handles optional leading `+`/`-` and rejects non-decimal digits or trailing garbage. Validate range `-99..=99` for `value` and `0..=1` for `mode`.
*   **Computation:** Occurs inside `oob_record_stride`. The C array logic is replaced by safe indexing.
*   **Synchronization:** None required (single-threaded).
*   **Output:** Occurs in `main` via `println!`.

## Observable behavior

**Input Consumption:**
*   Reads `argv[1]` and `argv[2]`.
*   `argv[1]` must be a valid base-10 integer representation: optional leading `+` or `-`, followed by one or more digits `[0-9]`. No whitespace allowed. Must parse to an `i32` within `-99..=99`.
*   `argv[2]` must be a valid base-10 integer representation: optional leading `+` or `-`, followed by one or more digits `[0-9]`. No whitespace allowed. Must parse to `0` or `1`.
*   If `argc != 3`, arguments are invalid.
*   EOF or empty strings result in parsing failure (`None` path).

**Output:**
*   **Success/Computed Result:** Prints the resulting integer followed by `\n`.
*   **Invalid Input / Rejected Mode:** Prints `invalid\n`.
*   **Exit Status:** Always `0`.
*   **Stderr:** Empty in all cases.

**Logic Trace (Contract vs C):**
1.  **Validation:** If `value` is outside `-99..=99` OR `mode` is not `0` or `1`, return `None`.
2.  **Mode 0 (`mode == 0`):**
    *   C Source: `record = count - 1`. Array has 3 records (indices 0, 1, 2). `count` is 3. `record` becomes 2. Index used: `2 * 2 + 1 = 5`. `records[5]` is `30`.
    *   Rust Contract: Returns `Some(30)`. Note: The contract explicitly defines this return value regardless of `value`, but the validation step happens first.
3.  **Mode 1 (`mode == 1`):**
    *   C Source: `record = count`. Index `3 * 2 + 1 = 7`. Array size is 6 elements (indices 0-5). Out-of-bounds access (Undefined Behavior).
    *   Rust Contract: Returns `None`. This is the "repaired behavior" for the OOB case.

## Step-by-step implementation

1.  **Argument Parsing in `main`:**
    *   Check `std::env::args().count() == 3`. If not, print `invalid` and exit 0.
    *   Parse `argv[1]` (first arg):
        *   Use `str.parse::<i32>()`. To strictly match C's `parse_arg` (which checks char-by-char for validity before calling `strtol`), it is safer to manually verify format or rely on the fact that `str::parse` handles optional sign and digits correctly, rejecting trailing invalid chars? No, `str::parse` accepts "123abc" as 123? No, `str::parse` returns error if not exact. However, C's `strtol` checks `end != text` (parsed something) and `*end == '\0'` (nothing left).
        *   Implementation detail: Use a custom check or `i32::from_str_radix`. A robust way to mimic C's strictness:
            ```rust
            fn parse_strict(s: &str, min: i32, max: i32) -> Option<i32> {
                if s.is_empty() { return None; }
                // Check for leading sign
                let start = if s.starts_with('+') || s.starts_with('-') { 1 } else { 0 };
                if start == 0 && !s.chars().next().unwrap().is_ascii_digit() { return None; }
                if start > 0 && (s.len() < 2 || !s[1..].chars().any(|c| c.is_ascii_digit())) { return None; }
                
                match s.parse::<i32>() {
                    Ok(v) if v >= min && v <= max => Some(v),
                    _ => None,
                }
            }
            ```
        *   Parse `argv[2]` (mode): Similar logic, range `0..=1`. Since mode is small, you can also check `s == "0" || s == "1" || s == "+0" ...` but generic parsing is safer if the contract implies standard integer rules. The C code uses `strtol` with base 10, so `+1` is valid.
    *   If either parse fails, print `invalid` and exit 0.

2.  **Call Helper:**
    *   Invoke `oob_record_stride(value, mode)`.

3.  **Implement `oob_record_stride`:**
    *   **Step 1: Validation.**
        *   Check `value < -99 || value > 99`. If true, return `None`.
        *   Check `mode != 0 && mode != 1`. If true, return `None`.
    *   **Step 2: Mode 0 Path.**
        *   Return `Some(30)`.
        *   *Note:* The contract says "Index the three record pairs... Mode 0 returns Some(30)". It does not require us to reconstruct the array logic, just return the constant. However, if we were to implement it structurally to match C's intent:
            ```rust
            let records = [value, 10, value + 1, 20, value + 2, 30];
            // count = 3. record index = 2. field 1 of record 2 is at index 2*2+1 = 5.
            records.get(5).copied() // This is Some(30) regardless of value? 
            // Wait, C: records[record * fields_per_record + 1]
            // record = count - 1 = 2.
            // index = 2*2 + 1 = 5.
            // records[5] is 30.
            // So yes, for Mode 0, the result is always 30.
            ```
    *   **Step 3: Mode 1 Path.**
        *   The C code attempts to access `records[count * fields_per_record + 1]`.
        *   `count` is 3. `fields_per_record` is 2. Index is `3*2+1 = 7`.
        *   Array size is 6. This is out of bounds.
        *   Rust Contract: Return `None`.

4.  **Output Formatting:**
    *   Match on the result:
        *   `Some(n)` -> `println!("{}", n);`
        *   `None` -> `println!("invalid");`
    *   Exit with `0`.

## Rust ownership and safety decisions

**C Pointers/Allocations vs Rust:**
*   The C source uses a stack-allocated array `int records[]`. No dynamic allocation (`malloc`/`free`).
*   Rust implementation uses a stack-allocated array literal `[i32; 6]` or constants. Ownership is local to the function scope and drops automatically.
*   No manual initialization rules apply other than literal assignment.

**Safe Types and Traits:**
*   Use `i32` for values.
*   Use `u8` for mode, but validate immediately.
*   `Option<i32>` is the return type to represent validity/error state without exceptions or global error codes.
*   Imports: `std::env`, `std::str::FromStr`.

**Bounds and Conversions:**
*   **Signed Conversion:** Parsing `argv` strings to `i32`. Ensure no overflow occurs during parsing (standard `parse` handles this by returning error).
*   **Bounds Checks:** The validation in `oob_record_stride` (`value < -99`) prevents any arithmetic overflow if we were to compute `value + 2` inside the helper. Since Mode 0 returns a constant `30`, intermediate computation is avoided, but if implemented structurally, `value + 2` would need to be checked or rely on the fact that `value <= 99` so `99+2=101` fits in `i32`.

**Missing/Invalid State:**
*   Represented by `None`.
*   The contract explicitly maps the C Undefined Behavior (Mode 1) to `None`.

## Boundary cases and verification

**Representative Inputs:**

| Input (`VALUE MODE`) | Expected Output | Branch/Invariant Exercised |
| :--- | :--- | :--- |
| `0 0` | `30` | Mode 0, valid value. |
| `99 0` | `30` | Max valid value, Mode 0. |
| `-99 0` | `30` | Min valid value, Mode 0. |
| `10 1` | `invalid` | Mode 1 (repaired OOB). |
| `+10 0` | `30` | Leading plus sign accepted. |
| `-10 0` | `30` | Negative value valid in range. |
| `100 0` | `invalid` | Value > 99 (rejected). |
| `-100 0` | `invalid` | Value < -99 (rejected). |
| `0 2` | `invalid` | Mode invalid (>=2). |
| `0 -1` | `invalid` | Mode invalid (<0). |
| `abc 0` | `invalid` | Non-numeric value. |
| `10 abc` | `invalid` | Non-numeric mode. |
| `10 0 extra` | `invalid` | Too many arguments (argc check). |
| `10` | `invalid` | Too few arguments. |
| `` `0` | `invalid` | Empty string for value. |

**Verification Properties:**
*   The helper `oob_record_stride` must return `None` for any `mode` other than 0 or 1, regardless of `value`.
*   The helper must return `None` for any `value` outside `-99..=99`, regardless of `mode`.
*   The helper must return `Some(30)` ONLY when `value` is in range AND `mode == 0`.
*   The CLI must exit 0 even on invalid input.
