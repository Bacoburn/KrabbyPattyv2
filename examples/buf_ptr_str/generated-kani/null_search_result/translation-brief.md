## Rust interface

The public API is defined by the contract. The helper must be exposed at `crate::lib.rs` (or the crate root depending on file structure) and called from `main`.

```rust
/// Helper function that mimics the C logic with safe bounds checking.
/// 
/// # Arguments
/// * `value` - An i32 value constrained to -99..=99 by the caller.
/// * `mode` - A u8 mode, constrained to 0 or 1 by the caller.
/// 
/// # Returns
/// * `Some(i32)` if computation succeeds (Mode 0).
/// * `None` if Mode is invalid, value is out of range, or in Mode 1
///   (repaired behavior for C's undefined path).
pub fn null_search_result(value: i32, mode: u8) -> Option<i32>
```

**Call Site:**
`main` must parse two arguments (`VALUE` and `MODE`) from command-line input. It calls `null_search_result`. If the result is `None`, it prints `"invalid\n"`. If `Some(val)`, it prints `"{val}\n"`.

**Responsibility Breakdown:**
1.  **Parsing**: `main` performs argument parsing, ensuring constraints `-99..=99` for value and `{0, 1}` for mode.
2.  **Validation**: `null_search_result` validates that `value` is in `-99..=99` and `mode` is `0` or `1`. If not, return `None`.
3.  **Computation**: Inside `null_search_result`, construct the record, find the separator, and extract the digit.
4.  **Output**: `main` prints the result followed by a newline. Exit status is always 0.

## Observable behavior

**Input Consumption:**
- Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
- If `argc != 3`, output `"invalid\n"` and exit 0.
- Each argument is parsed as a signed base-10 integer with optional leading `+` or `-`.
- **Delimiter/Format**: No whitespace allowed within the number string (strictly checked via `strtol` equivalent logic: if `*end != '\0'`, it's invalid).
- **Limits**:
    - `VALUE`: Must be in `[-99, 99]`.
    - `MODE`: Must be `0` or `1`.

**Success Path (Mode 0):**
- Constructs a virtual string: `"K:"` followed by the absolute last digit of value (`abs(value) % 10`) as ASCII char, then null.
- Finds first occurrence of `:`. It always exists in mode 0.
- Returns the integer value of the character immediately following `:`.
- **Output**: `<digit>\n` (e.g., `value=15` -> record `"K:5"` -> output `5`).

**Failure/Repaired Path (Mode 1):**
- C code has UB here because it dereferences `separator[1]` where `separator` is `NULL`.
- Rust contract requires returning `None`.
- **Output**: `invalid\n` (because the helper returns `None`, and `main` maps `None` to `"invalid"`).

**Invalid Argument Paths:**
- Malformed number, out of range, non-integer characters.
- **Output**: `invalid\n`.
- **Exit Status**: 0.
- **Stderr**: Empty.

## Step-by-step implementation

1.  **Implement `parse_arg` logic in `main`**:
    - Check `argc == 3`. If false, print `"invalid\n"` and return `0`.
    - Parse `argv[1]`:
        - Check for optional leading sign (`+` or `-`).
        - Convert remaining chars to integer. Reject if non-digit characters remain (except null terminator).
        - Check range: `-99 <= parsed_value <= 99`.
        - Store in local `value: i32`.
    - Parse `argv[2]`:
        - Same parsing logic.
        - Check range: `0 <= parsed_mode <= 1`.
        - Store in local `mode: u8`.
    - If any parsing step fails (invalid format, out of range), print `"invalid\n"` and return `0`.

2.  **Implement `null_search_result`**:
    - **Pre-computation Validation**:
        - Check `value >= -99 && value <= 99`. If false, return `None`.
        - Check `mode == 0 || mode == 1`. If false, return `None`.
    - **Record Construction**:
        - Compute `digit_char`: `char::from(b'0' + (value.abs() % 10) as u8)`.
        - Create a buffer or slice representing the record. Since we need to simulate `strchr`, constructing a small `String` or `[u8; 4]` is efficient.
          - Let's use a fixed array: `let record: [u8; 4] = b"K:"; record[2] = digit_char as u8; record[3] = 0;` (Wait, C code uses `\0`. In Rust, we can just search bytes).
          - Better approach for clarity and safety: Use a `Vec<u8>` or `[u8; 4]`.
          - `let mut record = [0u8; 4];`
          - `record[0] = b'K';`
          - `record[1] = if mode == 0 { b':' } else { b'=' };`
          - `record[2] = b'0' + (value.abs() % 10) as u8;`
          - `record[3] = 0;` (Null terminator not strictly needed for byte slice search if we pass length, but good for parity).
    - **Separator Search**:
        - Find the index of `b':'` in `record`.
        - `let sep_index = record.iter().position(|&b| b == b':');`
    - **Branching based on Mode and Result**:
        - If `mode == 1`:
            - The contract specifies returning `None` to repair UB.
            - Return `None`.
        - If `mode == 0`:
            - `sep_index` is guaranteed to be `Some(1)` because we inserted `':'` at index 1.
            - Check if `sep_index + 1 < record.len()`. Since len is 4 and index is 1, this is safe.
            - Extract the digit: `record[sep_index.unwrap() + 1]`.
            - Convert to `i32`: `(digit_char as i32) - ('0' as i32)`.
            - Return `Some(digit_value)`.

3.  **Output in `main`**:
    - Call `null_search_result(value, mode)`.
    - Match on result:
        - `Some(val)` -> `println!("{}", val)`
        - `None` -> `println!("invalid")`
    - Return `0`.

## Rust ownership and safety decisions

- **Pointers & Allocations**: No raw pointers are used. The C `strchr` logic is replaced by `.iter().position()`, which returns `Option<usize>`.
- **Borrows**: No long-lived references to external data. The record is constructed locally within the helper.
- **Initialization**: The `record` array must be fully initialized before reading. The contract implies strict construction: `K`, separator, digit, `\0`.
- **Invalid State Representation**: `None` represents both invalid inputs (caught by parser) and logical failure/UB repair (Mode 1 or out-of-bounds in helper).
- **Safe Types**:
    - `i32` for value.
    - `u8` for mode.
    - `[u8; 4]` for the record buffer.
    - `Option<usize>` for pointer/index replacement.
- **Bounds Checking**:
    - `record[sep_index.unwrap() + 1]` is safe because `sep_index` is `Some(1)` in Mode 0, and length is 4. Index 2 is valid.
    - In Mode 1, we explicitly return `None` before any potential invalid access, preventing UB.

## Boundary cases and verification

- **Value = -99**: `abs(-99) % 10 = 9`. Record `K:9`. Output `9`. (Boundary: Min Value)
- **Value = 99**: `abs(99) % 10 = 9`. Record `K:9`. Output `9`. (Boundary: Max Value)
- **Value = -5**: `abs(-5) % 10 = 5`. Record `K:5`. Output `5`.
- **Mode = 0, Value = 0**: `abs(0) % 10 = 0`. Record `K:0`. Output `0`.
- **Mode = 1**: Always returns `None`. Output `invalid`. (Repaired UB path).
- **Invalid Mode = 2**: Caught by parser or helper validation. Output `invalid`.
- **Value = -100**: Caught by parser range check. Output `invalid`.
- **Empty Argument**: Caught by parsing logic (`end == text`). Output `invalid`.
- **Non-digit chars**: Caught by parsing logic. Output `invalid`.

**Verification Properties:**
- Helper returns `None` for all `value < -99`, `value > 99`, or `mode not in {0, 1}`.
- Helper returns `Some(digit)` for all valid `value` and `mode=0`.
- `main` outputs `invalid\n` for any `None` result or parse failure.
- Exit status is always `0`.
