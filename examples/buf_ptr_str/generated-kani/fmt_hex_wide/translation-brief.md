## Rust interface

**Public Contract (`fmt_hex_wide`)**:
```rust
pub fn fmt_hex_wide(value: i32, mode: u8) -> Option<u64>
```

**CLI Entry Point (`main`)**:
- Must be defined in `src/main.rs`.
- Parses `argv[1]` as `i32` (range `-99..=99`) and `argv[2]` as `u8` (value `0` or `1`).
- Calls `fmt_hex_wide(value, mode)`.
- If `Some(result)`, prints `result` formatted as 16 lowercase hex digits with leading zeros, followed by `\n`.
- If `None`, prints `"invalid\n"`.
- Exit status is always `0`. `stderr` is always empty.

## Observable behavior

**Input Parsing**:
- **Arguments**: Exactly 3 arguments required (`argc == 3`). Missing or extra arguments trigger "invalid".
- **VALUE (`argv[1]`)**:
    - Must start with optional `'+'` or `'-'`, followed by digits `0-9`. No whitespace allowed.
    - Parsed as base-10 signed integer.
    - Valid range: `-99` to `99`.
    - Invalid inputs (overflow, non-digit chars after number, empty string, out of range) result in `None` -> prints "invalid".
- **MODE (`argv[2]`)**:
    - Must start with optional `'+'` or `'-'`, followed by digits.
    - Parsed as unsigned integer.
    - Valid values: `0` or `1`. Any other value results in `None` -> prints "invalid".

**Computation & Output**:
- **Success Path**:
    - Compute `u = value.unsigned_abs()` (treating negative `value` as its absolute magnitude).
    - Compute `result = 0x1_0000_0000 + u`. Note: `0x1_0000_0000` is $2^{32}$. Since `u <= 99`, `result` fits in `u64` and exceeds `u32::MAX`.
    - Format `result` as `%016x` (lowercase hex, width 16, zero-padded).
    - Print to `stdout`.
- **Failure Path**:
    - Print `"invalid\n"` to `stdout`.

**Exit Status**: Always `0`.

## Step-by-step implementation

1.  **Implement `fmt_hex_wide`**:
    -   **Input Check**: If `mode != 0 && mode != 1`, return `None`.
    -   **Input Check**: If `value < -99 || value > 99`, return `None`.
    -   **Computation**:
        ```rust
        let unsigned_abs = if value == i32::MIN { u64::MAX } else { value.unsigned_abs() as u64 };
        // Note: value is bounded by -99..=99, so standard unsigned_abs is safe and correct.
        // However, using value.unsigned_abs() directly on the checked range is safe.
        
        let base = 0x1_0000_0000_u64;
        let result = base + value.unsigned_abs();
        Some(result)
        ```
    -   **Return**: `Option<u64>`.

2.  **Implement `main`**:
    -   Check `std::env::args().len() != 3`. If so, print `"invalid\n"` and exit 0.
    -   Retrieve `argv[1]` and `argv[2]`. Handle missing indices gracefully (though len check covers it).
    -   **Parse VALUE**:
        -   Use a safe parsing function for `i32` with range validation `-99..=99`.
        -   Example helper or manual logic: Check first char for sign, then digits. Ensure no trailing chars.
        -   If parsing fails or out of range, goto `invalid_print`.
    -   **Parse MODE**:
        -   Use a safe parsing function for `u8` with value validation `0..=1`.
        -   Same strict checking: sign allowed, digits only, no trailing chars.
        -   If parsing fails or not 0/1, goto `invalid_print`.
    -   **Call Helper**: `match fmt_hex_wide(value, mode) { ... }`
    -   **Output**:
        -   `Some(v)`: `println!("{:016x}", v);`
        -   `None`: `println!("invalid");`
    -   Exit with status 0.

3.  **Detailed Parsing Logic for CLI (to match C `parse_arg`)**:
    -   The C `parse_arg` allows optional leading `+` or `-`. It uses `strtol` which handles locale but we stick to standard ASCII digits.
    -   Manual parse is safer to avoid `strto...` overflow UB/complexity in Rust, given the small ranges.
    -   **VALUE Parse**:
        1. Check if string is empty -> Invalid.
        2. Index `i = 0`. Sign `s = 1`.
        3. If `chars[i] == '+'`, `i += 1`. Else if `chars[i] == '-'`, `i += 1; s = -1`.
        4. If `i >= len` -> Invalid (no digits).
        5. Loop while `i < len` and `chars[i].is_ascii_digit()`: accumulate value.
        6. If `i != len` -> Invalid (trailing non-digit).
        7. Apply sign: `val = s * val`.
        8. Check `val >= -99 && val <= 99`. If not, Invalid.
    -   **MODE Parse**:
        1. Similar parsing for unsigned. Allow optional `+` or `-` (note: C code allows `-` mode which becomes positive? No, `strtol` on `"-1"` is `-1`. Wait, `parse_arg` takes `int *out`. If input is `"-0"`, value is 0. If input is `"+0"`, value is 0. The constraint is `minimum=0, maximum=1`. So negative values are rejected by `value < minimum`.
        2. Accumulate unsigned value.
        3. Check `val >= 0 && val <= 1`.

## Rust ownership and safety decisions

-   **Integer Conversion**:
    -   `i32::unsigned_abs()` is safe for `-99..=99`. It never overflows because `abs(-2147483648)` would overflow, but our range is tiny.
    -   Addition `0x1_0000_0000_u64 + u64` does not overflow `u64`.
-   **Formatting**:
    -   Use `{:#016x}`? No, standard hex lower case with zero padding is `{:016x}`. Note that Rust's `x` formatter uses lowercase letters by default.
    -   Width 16 ensures leading zeros are padded if the number is less than $16^{16}$. Since our max value is $\approx 2^{32}$, it will have 9-10 hex digits, so padding to 16 is required.
-   **String Indices**:
    -   When iterating `argv[1].as_bytes()` or chars, use byte checks for ASCII optimization if desired, but standard char iteration is fine given the short lengths and simple constraints.

## Boundary cases and verification

| Input (`VALUE`, `MODE`) | Expected Output | Notes |
| :--- | :--- | :--- |
| `0`, `0` | `0000000100000000` | Min abs value, mode 0 |
| `99`, `0` | `0000000100000063` | Max abs value, mode 0 ($99 = 0x63$) |
| `-99`, `1` | `0000000100000063` | Negative input, mode 1 (repaired UB path) |
| `50`, `2` | `invalid` | Mode out of range |
| `100`, `0` | `invalid` | Value out of range |
| `-100`, `0` | `invalid` | Value out of range |
| `+10`, `+1` | `000000010000000A` | Explicit signs, valid |
| `-`, `0` | `invalid` | Missing digits for value |
| `10`, `-` | `invalid` | Missing digits for mode (value -1 < 0) |
| `10a`, `0` | `invalid` | Trailing non-digit in value |
| `10`, `0a` | `invalid` | Trailing non-digit in mode |
| `0`, `3` | `invalid` | Mode too high |
| `0`, `-1` | `invalid` | Mode negative (parsed as -1, rejected by range check) |

**Verification Properties**:
-   The helper `fmt_hex_wide` must strictly enforce the `-99..=99` and `0..1` bounds before any arithmetic.
-   The CLI must reject any trailing characters after the number.
-   The output format is strictly 16 hex digits, lowercase.
