## Rust interface

The crate root must expose exactly one public function:

```rust
pub fn oob_read_index(value: i32, mode: u8) -> Option<i32>
```

**Usage in `main`:**
- `main` is responsible for CLI parsing, error formatting, and process termination.
- The helper `oob_read_index` performs the core logic: validation, array lookup, and safe failure handling.
- **Input Parsing**: Handled by `main`. Must read exactly two arguments (`VALUE`, `MODE`).
- **Computation**: Handled inside `oob_read_index`.
- **Synchronization**: None required (single-threaded).
- **Output**: Handled by `main`. Prints the integer result or "invalid".

## Observable behavior

**Input Consumption:**
- The program expects exactly two command-line arguments (`argv[1]`, `argv[2]`).
- If `argc != 3`, output `invalid` and exit 0.
- **Argument Format**: Each argument must be a valid base-10 integer with an optional leading `+` or `-`. No whitespace is permitted within the number string. The entire string must be consumed (no trailing characters allowed).
- **Range Constraints**:
    - `VALUE`: Must be in range `-99..=99`.
    - `MODE`: Must be `0` or `1`.

**Rejection Paths (Output: `invalid\n`, Exit 0):**
1. Incorrect number of arguments (`argc != 3`).
2. First argument fails parsing (non-integer, out of bounds `-99..=99`, trailing chars).
3. Second argument fails parsing (non-integer, out of bounds `0..=1`, trailing chars).

**Computation Paths:**
- **Mode 0**: Computes index `abs(value) % 5` and retrieves from `[3, 7, 11, 15, 19]`. Since `value` is clamped to `-99..=99`, `abs(value)` fits in `i32` and `% 5` yields `0..4`. Safe access.
- **Mode 1**: The contract mandates returning `None` (mapped to "invalid" output) instead of performing the C undefined behavior (out-of-bounds array access).

**Output Success Paths:**
- Returns the integer value from the array at the computed index, followed by a newline (`\n`).
- Exit status `0`.
- Empty `stderr`.

## Step-by-step implementation

1.  **Main Entry & Argument Count Check**:
    - Use `std::env::args()` or `std::env::args_os()`.
    - Check if the iterator length is exactly 3 (program name + 2 args). If not, print `"invalid"` to stdout and exit with status `0`.

2.  **Argument Extraction**:
    - Collect arguments into `Vec<String>` or access by index from `args()`.
    - Let `arg1` be the second element (index 1) and `arg2` be the third (index 2).

3.  **Parse VALUE (`arg1`)**:
    - Use `i64::from_str_radix(&arg1, 10)` or a custom parser matching C's `strtol` logic for strictness regarding leading signs and trailing chars.
    - *Recommendation*: Use `arg1.parse::<i64>().ok()`? No, standard parse allows whitespace stripping in some contexts or might behave differently on edge cases than C's `strtol`. The C code explicitly checks `*text != '+' && ...` and `end == text || *end != '\0'`.
    - *Strict Rust Implementation*:
        ```rust
        fn parse_strict(s: &str) -> Option<i64> {
            if s.is_empty() { return None; }
            let mut chars = s.chars();
            match chars.next() {
                Some('+') | Some('-') => {} // valid start
                Some(c) if c.is_ascii_digit() => {} // valid start
                _ => return None, // invalid start char
            }
            // Ensure no other non-digit chars if it started with sign
            if s.len() > 1 && !s[1..].chars().all(|c| c.is_ascii_digit()) {
                 return None;
            }
            // Actually, C logic: strtol handles +/- then digits. 
            // Simpler: use i64::from_str_radix which is strict by default (no trailing).
            // But it rejects leading '+' in some versions? No, parse() allows '+'.
            // Let's stick to standard parse::<i64>() but check range manually.
            s.parse::<i64>().ok().filter(|&v| v >= -99 && v <= 99)
        }
        ```
    - If parsing fails or range check fails, print `"invalid"` and exit 0.

4.  **Parse MODE (`arg2`)**:
    - Parse `arg2` into `u8` (or `i32` then cast).
    - Must be exactly `0` or `1`.
    - If parsing fails or value is not 0/1, print `"invalid"` and exit 0.

5.  **Call Helper**:
    ```rust
    let result = oob_read_index(value as i32, mode as u8);
    ```

6.  **Output Result**:
    - If `result.is_some()`, print the value using `println!("{}", result.unwrap())`.
    - If `result.is_none()`, print `"invalid"`.
    - Exit with status `0`.

7.  **Helper Logic (`oob_read_index`)**:
    - **Validation**:
        ```rust
        if value < -99 || value > 99 {
            return None;
        }
        if mode != 0 && mode != 1 {
            return None;
        }
        ```
    - **Mode 1 Handling (Repaired UB)**:
        ```rust
        if mode == 1 {
            return None;
        }
        ```
    - **Mode 0 Computation**:
        - Calculate index: `let abs_val = value.abs();`
        - `let index = (abs_val % 5) as usize;`
        - Define array: `const SAMPLES: [i32; 5] = [3, 7, 11, 15, 19];`
        - Safe access: `SAMPLES.get(index).copied()`
        - Return the result (which will be `Some(val)` because `index` is guaranteed `0..4`).

## Rust ownership and safety decisions

- **No Heap Allocations**: The array `SAMPLES` should be a static constant (`const`) to avoid runtime allocation. This aligns with C's stack/static array behavior.
- **Type Conversions**:
    - `value: i32` is passed directly. Internal `abs()` returns `i32`. Modulo `% 5` on `i32` is safe. Casting to `usize` for indexing is safe because the result of `% 5` is strictly `< 5`.
    - `mode: u8` is compared against literals `0` and `1`.
- **Safe Access**: Use `[T; N].get(index)` instead of direct indexing `[index]`. This prevents panics if logic errors occur, returning `None` which matches the contract's repair strategy.
- **Parsing Safety**: Avoid unsafe pointer arithmetic. Use Rust's standard library string parsing (`parse`) which handles endianness and overflow automatically for `i64`. Verify range `-99..=99` manually to match C's `minimum/maximum` checks exactly.

## Boundary cases and verification

1.  **Edge Valid Inputs**:
    - `value = 99, mode = 0`: `abs(99) % 5 = 4`. Index 4 -> `19`. Output: `19`.
    - `value = -99, mode = 0`: `abs(-99) % 5 = 4`. Index 4 -> `19`. Output: `19`.
    - `value = 0, mode = 0`: `abs(0) % 5 = 0`. Index 0 -> `3`. Output: `3`.
    - `value = 5, mode = 0`: `abs(5) % 5 = 0`. Index 0 -> `3`. Output: `3`.

2.  **UB Repair**:
    - `mode = 1` (any valid value): Returns `None` -> Output `invalid`. Verifies the repair of out-of-bounds access.

3.  **Input Validation Boundaries**:
    - `value = 100`: Out of range. Output `invalid`.
    - `value = -100`: Out of range. Output `invalid`.
    - `mode = 2`: Invalid mode. Output `invalid`.
    - `mode = 0` (valid), `value = "99.5"`: Parse failure. Output `invalid`.
    - `value = "+5", mode = "1"`: Valid parse. Mode 1 -> `invalid`.

4.  **CLI Edge Cases**:
    - No args (`argc == 1`): Output `invalid`.
    - One arg (`argc == 2`): Output `invalid`.
    - Four args (`argc == 4`): Output `invalid`.
    - Non-numeric mode (`value = "10", mode = "a"`): Output `invalid`.

5.  **Invariants to Check**:
    - `oob_read_index` always returns `None` for `mode != 0` (within valid modes 0/1).
    - `oob_read_index` never accesses out-of-bounds memory; it relies on `.get()`.
    - Output format is strictly `<int>\n` or `invalid\n` with no extra whitespace.
