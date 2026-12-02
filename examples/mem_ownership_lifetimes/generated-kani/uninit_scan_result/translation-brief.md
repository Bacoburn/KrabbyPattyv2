## Rust interface

**Public Function Signature:**
```rust
pub fn uninit_scan_result(value: i32, mode: u8) -> Option<i32>
```

**Call Graph & Responsibilities:**
1.  `main`:
    *   Parses command-line arguments (`std::env::args`).
    *   Validates argument count is exactly 3 (program name + 2 args).
    *   Converts string arguments to `i32` and `u8`.
    *   Calls `uninit_scan_result`.
    *   Handles output formatting: prints the integer if `Some`, else `"invalid"`, followed by `\n`.
    *   Exits with status 0.
2.  `uninit_scan_result`:
    *   **Input Validation**: Rejects `value` outside `-99..=99` and `mode` not in `{0, 1}`. Returns `None` immediately.
    *   **Logic**:
        *   If `mode == 0`, returns `Some(value)`.
        *   If `mode == 1`, returns `None`.
    *   Note: The function name implies "uninitialized scan result," but per the contract, we do **not** simulate the UB. We strictly return `None` for mode 1 and `Some(value)` for mode 0. The "no integer was written" concept is represented by the `None` return type, distinct from an uninitialized memory value.

## Observable behavior

**Input Consumption:**
*   Reads from `std::env::args()`.
*   Expects exactly 3 arguments: `[program_name, VALUE_STR, MODE_STR]`.
*   `VALUE_STR`: Base-10 integer. Optional leading `+` or `-`. No whitespace. Must parse to an `i32` within `-99..=99`.
*   `MODE_STR`: Base-10 integer. Optional leading `+` or `-`. No whitespace. Must parse to a `u8` equal to `0` or `1`.

**Parsing & Limits:**
*   The contract requires rejecting values outside the specific CLI bounds (`-99..=99`) and invalid modes (`!0 && !1`) inside the helper via early return `None`. However, `main` must also validate that the strings represent valid integers within these ranges before calling the helper to ensure correct error messages ("invalid") vs. logical errors handled by the helper.
*   Actually, looking at the C source, `parse_arg` does the range check. The Rust contract says: "reject values outside `-99..=99` ... with `None` **before** computing". This implies the helper itself is the gatekeeper for validity in a verifier context, but for CLI, we must map parse failures to `"invalid"`.
*   Correct Interpretation:
    *   `main` parses strings. If string parsing fails (non-digit, out of `i32` range for `value`, out of `u8` range for `mode`), print `"invalid"`.
    *   If strings parse successfully to `value: i32` and `mode: u8`, call `uninit_scan_result(value, mode)`.
    *   Inside `uninit_scan_result`: If `value` is outside `-99..=99` OR `mode` is not `0` or `1`, return `None`.

**Output & Exit Status:**
*   **Success/Invalid**: Always exit status 0. Stderr is empty.
*   **Valid Input (Mode 0)**: Print `<value>\n`. (Helper returns `Some(value)`).
*   **Valid Input (Mode 1)**: Print `"invalid\n"`. (Helper returns `None` due to contract requirement for mode 1).
*   **Invalid Input (Parse Fail)**: Print `"invalid\n"`.

## Step-by-step implementation

1.  **Implement `uninit_scan_result`**:
    *   Inputs: `value: i32`, `mode: u8`.
    *   Check if `value < -99` or `value > 99`. If true, return `None`.
    *   Check if `mode != 0` and `mode != 1`. If true, return `None`.
    *   Branch on `mode`:
        *   If `mode == 0`, return `Some(value)`.
        *   If `mode == 1`, return `None`.
    *   *Note*: The C source's UB path is mapped to this explicit `None` return.

2.  **Implement `main`**:
    *   Get arguments: `let args: Vec<String> = std::env::args().collect();`.
    *   Check `args.len() != 3`. If false, print `"invalid"` and exit 0.
    *   Extract `val_str = &args[1]`, `mode_str = &args[2]`.

3.  **Parse `value`**:
    *   Attempt to parse `val_str` into `i32`: `let parsed_value: i32 = val_str.parse().map_err(|_| ())?;`.
    *   If parse fails, print `"invalid"` and exit 0.

4.  **Parse `mode`**:
    *   Attempt to parse `mode_str` into `u8`: `let parsed_mode: u8 = mode_str.parse().map_err(|_| ())?;`.
    *   If parse fails (e.g., negative number, >255), print `"invalid"` and exit 0.

5.  **Invoke Helper**:
    *   Call `result = uninit_scan_result(parsed_value, parsed_mode);`.

6.  **Output**:
    *   Match on `result`:
        *   `Some(v)` -> `println!("{}", v);`
        *   `None` -> `println!("invalid");`
    *   Exit 0.

**Verification of Contract Requirements:**
*   The contract states: "Reject values outside `-99..=99` ... with `None`". This is handled inside the helper in step 1.
*   However, standard CLI behavior usually validates parseability first. If I pass `"100"`, it parses to `i32` successfully. Then `uninit_scan_result(100, 0)` returns `None`. The output will be `"invalid"`. This matches the C behavior where `parse_arg` checks ranges and returns failure, leading to `"invalid"` output.
*   If I pass `"abc"`, parsing fails in `main`, output `"invalid"`. Matches C.

**Pseudocode for Helper:**
```rust
pub fn uninit_scan_result(value: i32, mode: u8) -> Option<i32> {
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }
    
    match mode {
        0 => Some(value),
        1 => None, // Contract: Mode 1 returns None (repaired UB)
        _ => None,
    }
}
```

## Rust ownership and safety decisions

*   **No Pointers/Unsafe**: The program requires no raw pointer manipulation. C's `snprintf` buffer and `sscanf` destination are replaced by safe Rust string parsing (`str::parse`) and immediate value computation.
*   **Memory Management**: All strings are owned by the `Vec<String>` from `env::args()`. Slices are used locally. No explicit allocation or deallocation is needed beyond standard library string handling.
*   **Type Safety**:
    *   `i32` for value. Rust's `parse::<i32>()` handles base-10 conversion with sign detection automatically.
    *   `u8` for mode. `parse::<u8>()` ensures the value fits in 8 bits.
*   **Bounds Checking**: Explicit checks in `uninit_scan_result` replicate C's `value < minimum || value > maximum`. Rust's integer overflow is not a concern here because we restrict inputs to safe ranges and use standard `i32`/`u8` types which wrap on overflow, but our logic prevents reaching invalid states that would cause logical errors. We explicitly clamp/check rather than relying on UB wrapping.
*   **Error Representation**: `Option<i32>` is used as the safe substitute for "did an integer get written?". `Some(v)` means a valid integer was conceptually written/returned. `None` means it was not (either due to invalid input or mode 1).

## Boundary cases and verification

**Representative Inputs:**

| Input (VALUE MODE) | Parsed Value | Parsed Mode | Helper Return | CLI Output | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `50 0` | 50 | 0 | `Some(50)` | `50\n` | Basic success path. |
| `-99 0` | -99 | 0 | `Some(-99)` | `-99\n` | Lower bound of range. |
| `99 0` | 99 | 0 | `Some(99)` | `99\n` | Upper bound of range. |
| `100 0` | 100 | 0 | `None` | `invalid\n` | Value out of bounds (-99..=99). |
| `-100 0` | -100 | 0 | `None` | `invalid\n` | Value out of bounds. |
| `50 1` | 50 | 1 | `None` | `invalid\n` | Mode 1 (UB repair). |
| `50 2` | 50 | 2 | `None` | `invalid\n` | Invalid mode. |
| `0 1` | 0 | 1 | `None` | `invalid\n` | Zero value, invalid mode. |
| `abc 0` | Fail | - | - | `invalid\n` | Parse failure for value. |
| `50 xyz` | Fail | - | - | `invalid\n` | Parse failure for mode. |
| `-99 1` | -99 | 1 | `None` | `invalid\n` | Lower bound, invalid mode. |
| `99 1` | 99 | 1 | `None` | `invalid\n` | Upper bound, invalid mode. |

**Verification Properties:**
1.  **Contract Compliance**: `uninit_scan_result` must return `None` for mode 1 regardless of value validity (as long as it's within range, but actually even if out of range, the range check happens first). The contract says "Represent the successful parse as a value and return `None` in mode 1." This implies if the value *were* validly parsed, mode 1 forces `None`.
2.  **Invariant**: For any input where `uninit_scan_result` returns `Some(v)`, `v` must equal the original input value.
3.  **Determinism**: The output is purely determined by the arguments. No external state or randomness.
4.  **Safety**: No undefined behavior occurs in the Rust translation. The "uninitialized read" UB of the C code is explicitly prevented by returning `None` instead of reading from an uninitialized stack variable or buffer.

**Edge Cases for Verifier:**
*   Call `uninit_scan_result(i32::MIN, 0)` -> Should return `None` (range check).
*   Call `uninit_scan_result(i32::MAX, 0)` -> Should return `None` (range check).
*   Call `uninit_scan_result(50, u8::MAX)` -> Should return `None` (mode check).
