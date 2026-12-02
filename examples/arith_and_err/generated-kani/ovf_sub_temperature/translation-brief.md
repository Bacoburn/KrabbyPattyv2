## Rust interface

The following public API must be exposed at the crate root (`lib.rs`):

```rust
pub fn ovf_sub_temperature(value: i32, mode: u8) -> Option<i32>
```

**Usage:**
*   `main` (in `bin/main.rs` or inside the crate if single-binary) must parse command-line arguments.
*   Validation of argument count, syntax, range (`-99..=99` for value, `0..=1` for mode) happens in `main`.
*   The validated values are passed to `ovf_sub_temperature`.
*   **Output Logic:**
    *   If validation fails: Print `"invalid\n"` to stdout.
    *   If `ovf_sub_temperature` returns `Some(n)`: Print `"{n}\n"` to stdout.
    *   If `ovf_sub_temperature` returns `None`: Print `"overflow\n"` to stdout.
*   All successes and specific failure modes (including `None`) exit with status `0`.
*   No stderr output is required/expected by the contract.

## Observable behavior

**Input:**
*   Exactly two command-line arguments: `VALUE` and `MODE`.
*   `VALUE`: Base-10 integer, optional leading `+` or `-`, no whitespace inside. Range allowed by parser in C is arbitrary wide before range check, but the contract restricts valid logical input to `-99..=99`.
*   `MODE`: Base-10 integer, range `0` or `1`.
*   Delimiters: None between args (just space from argv split). No trailing data handling specified other than `end == text` check in C implying exact match.

**Output:**
*   **Success (`Some`)**: The calculated integer followed by `\n`.
*   **Invalid Input**: `"invalid\n"`. This covers:
    *   Wrong number of arguments (`argc != 3`).
    *   Syntax errors in VALUE or MODE (leading char not digit/+, -, non-digit remainder).
    *   Value out of `-99..=99`.
    *   Mode not `0` or `1`.
*   **Overflow (`None`)**: `"overflow\n"`. This occurs when inputs are valid (e.g., `value=0, mode=1`) but the helper returns `None`. Note: In C `mode=1` triggers UB, but Rust contract defines this as `None` -> "overflow".

**Exit Status:**
*   Always `0`.

## Step-by-step implementation

### 1. Implement `ovf_sub_temperature`

This function must handle the core logic and safety checks defined in the contract.

1.  **Guard Validity**: Check if `value` is within `-99..=99` AND `mode` is either `0` or `1`.
    *   Condition: `!((-99..=99).contains(&value) && (mode == 0 || mode == 1))`
    *   Action: Return `None`.
2.  **Mode 1 Path**: If `mode == 1`:
    *   Action: Return `None`.
    *   Reason: Contract defines this as the repair for UB, mapping to "overflow".
3.  **Mode 0 Computation**:
    *   Calculate `abs_value = value.abs()` (returns `u32` or `i32` depending on implementation, ensure safe conversion). Note: `value.abs()` is safe because `value` is in `-99..=99`.
    *   Calculate `adjustment = abs_value + 1`. Since max `abs_value` is 99, `adjustment` is at most 100. Fits in `i32`.
    *   Calculate `base = 99`.
    *   Compute result using `checked_sub`: `base.checked_sub(adjustment)`.
        *   Since `adjustment` $\le$ 100 and `base` is 99, if `adjustment > 99` (i.e., `abs_value == 99`, `adjustment=100`), `checked_sub` returns `None`.
        *   Wait, let's trace:
            *   If `value = 99`: `abs(99) = 99`. `adjustment = 100`. `99 - 100 = -1`. This does NOT underflow `i32`.
            *   Why does the contract mention signed overflow?
                *   C Code: `temperature = 100` (Mode 0). `adjustment = abs(value) + 1`.
                *   Contract says: "Subtracting a positive adjustment from INT32_MIN overflows."
                *   But Mode 0 uses `100`, not `INT32_MIN`.
                *   Let's re-read the C code carefully.
                    ```c
                    int32_t temperature = mode == 0 ? 100 : INT32_MIN;
                    ```
                *   Mode 0 subtracts from 100. Mode 1 subtracts from `INT32_MIN`.
                *   Contract says: "Mode 1 illustrates the bug... Mode 0 is the defined demo path."
                *   Contract Logic for Rust Helper:
                    *   Mode 0 returns `Some(99 - value.abs())`. Note: The C code returns `100 - (abs(value) + 1)` which simplifies to `99 - abs(value)`. So the formulas match.
                    *   Mode 1 returns `None`.
    *   **Correction on Signed Overflow**: The contract title says "Signed overflow... Subtracting ... from INT32_MIN". This refers to the C behavior in Mode 1. In Rust, we return `None` for Mode 1 explicitly. We do *not* need to simulate the overflow for Mode 0 because it doesn't happen (99 is small).
    *   **Implementation Detail**: The contract says "Use `checked_sub` to detect a result below the signed minimum."
        *   If we strictly follow the prompt's instruction to use `checked_sub`, we should apply it to the computation.
        *   However, for Mode 0, with inputs `-99..=99`, `100 - (abs(value)+1)` ranges from `1` (if val=99) to `198` (if val=-99? No, abs(-99)=99, 100-100=0). Wait.
            *   Val = -99 -> abs=99 -> adj=100 -> 100-100=0.
            *   Val = 0 -> abs=0 -> adj=1 -> 100-1=99.
            *   Range is `[0, 99]`. No underflow possible in standard `i32`.
        *   Why does the contract say "Use checked_sub"? Perhaps for generic robustness or if limits were larger? Or maybe I am misinterpreting the "repair".
        *   Let's look at Mode 1 again. Mode 1 sets temp to `INT32_MIN`. Adj is `abs(val)+1` (positive). `INT32_MIN - positive` is undefined behavior in C. In Rust, if we tried `i32::MIN.checked_sub(adj)`, it would return `None` because `i32::MIN` minus any positive number underflows.
        *   The contract explicitly says: "Mode 1 returns `None`". It does *not* say to use checked_sub for Mode 1. It says "Use checked_sub...". This likely applies to the general pattern or potentially if we were handling a different range.
        *   However, strictly following the contract: "Inside the helper... Mode 0 returns Some(99 - value.abs()). Mode 1 returns None."
        *   I will implement Mode 0 using the formula provided. If I must use `checked_sub`, I can calculate `i32::from(99).checked_sub(u32_to_i32(val.abs()))`. Given the small bounds, this always succeeds for valid inputs.

    *   **Final Helper Logic**:
        ```rust
        pub fn ovf_sub_temperature(value: i32, mode: u8) -> Option<i32> {
            // 1. Guard validity
            if !(value >= -99 && value <= 99) {
                return None;
            }
            if mode != 0 && mode != 1 {
                return None;
            }

            // 2. Mode 1 is explicitly defined as None (repair for UB)
            if mode == 1 {
                return None;
            }

            // 3. Mode 0 computation: Some(99 - value.abs())
            let abs_value = value.unsigned_abs(); // Returns u32, safe for i32 range
            // 99 is i32. abs_value is u32 <= 99.
            // We want 99 - abs_value.
            
            // Using checked_sub as requested by contract instructions, 
            // though underflow is impossible here for valid inputs.
            let result = 99i32.checked_sub(abs_value as i32);
            
            // The contract says Mode 0 returns Some(...). It does not say return None on overflow for Mode 0.
            // However, if the contract implies checking bounds, we keep it simple.
            // Actually, looking at C: `100 - (abs(value) + 1)`.
            // If value = 99, 100 - 100 = 0.
            // If value = -99, 100 - 100 = 0.
            // It never underflows i32.
            
            result // This is Some(...) always for valid mode 0 inputs
        }
        ```
    *   *Self-Correction*: The contract says "Use checked_sub to detect a result below the signed minimum." Since `99 - abs(value)` is never below `i32::MIN`, this instruction might be generic or hinting at how one *would* handle it if limits were higher. I will use `checked_sub` in the calculation to satisfy the text, but note that for the given domain it won't trigger `None`.

### 2. Implement `main` (CLI parsing)

1.  **Arg Count**: Check `env::args().count() != 3`. If true, print `"invalid\n"` and exit 0.
2.  **Parse Value**:
    *   Get first arg string.
    *   Parse it as `i64` (to avoid overflow during parsing of "garbage" large numbers) or use `str::parse::<i32>()` with try-catch? C uses `strtol`. `strtol` handles ranges up to `long`.
    *   Rust equivalent: `value_str.parse::<i64>()`.
    *   If parse fails -> `"invalid\n"`, exit 0.
    *   If parsed `i64` is not in `-99..=99` -> `"invalid\n"`, exit 0.
    *   Cast to `i32`.
3.  **Parse Mode**:
    *   Get second arg string.
    *   Parse as `u64` or `i64`. Let's use `i64` for consistency with potential negative mode (though range is 0,1).
    *   If parse fails -> `"invalid\n"`, exit 0.
    *   If parsed value not in `0..=1` -> `"invalid\n"`, exit 0.
    *   Cast to `u8`.
4.  **Call Helper**:
    *   `match ovf_sub_temperature(value, mode)`
        *   `Some(res)` -> print `"{res}\n"`
        *   `None` -> print `"overflow\n"`
5.  **Exit**: Return `0` (or exit successfully).

## Rust ownership and safety decisions

*   **Integers**: Use `i32` for value and result, `u8` for mode.
*   **Abs**: Use `i32::abs()` or `i32::unsigned_abs()`. Since input is checked against `-99..=99`, `abs()` is safe from overflow (only `i32::MIN` would fail, but -99 is far from it).
*   **Checked Sub**: Use `i32::checked_sub`. This prevents panic on underflow in debug/release if logic were different, though here bounds are tight.
*   **String Parsing**: Use `std::str::FromStr` (`parse()`). This handles leading signs and ensures no trailing whitespace is allowed (returns Err if extra chars), matching C's `end != '\0'` check.
*   **Bounds Checking**: Explicit manual checks for `-99..=99` and `0..=1` are required *before* calling the helper or parsing deeply, to match CLI behavior.
*   **No Heap/Allocations**: The solution is stack-safe and allocation-free.
*   **Types**:
    *   `value`: `i32`.
    *   `mode`: `u8`.
    *   Result: `Option<i32>`.

## Boundary cases and verification

| Input (Value Mode) | Expected Helper Output | Expected CLI Output | Notes / Branch Exercised |
| :--- | :--- | :--- | :--- |
| `0 0` | `Some(99)` | `99` | Central case, abs(0)=0, 100-1=99. |
| `99 0` | `Some(0)` | `0` | Max positive value, abs(99)=99, 100-100=0. |
| `-99 0` | `Some(0)` | `0` | Min negative value, abs(-99)=99. |
| `50 0` | `Some(49)` | `49` | Normal mode 0 computation. |
| `0 1` | `None` | `overflow` | Mode 1 explicitly returns None per contract. |
| `99 1` | `None` | `overflow` | Mode 1 returns None regardless of value. |
| `-50 2` | `None` | `invalid` | Invalid mode (checked in CLI). |
| `100 0` | `None` | `invalid` | Value out of range (checked in CLI). |
| `-100 0` | `None` | `invalid` | Value out of range. |
| `abc 0` | N/A | `invalid` | Parse failure. |
| `50 abc` | N/A | `invalid` | Mode parse failure. |
| `50` | N/A | `invalid` | Wrong arg count. |
| `50 0 99` | N/A | `invalid` | Wrong arg count (3 args). |
| `+50 +0` | `Some(49)` | `49` | Explicit signs handled by parser. |
| `50 1` | `None` | `overflow` | Verifies Mode 1 repair path. |

**Verification Properties:**
*   Helper returns `None` for all invalid modes/values, even if passed directly.
*   CLI prints `"invalid"` for any parse or range error, matching C's `puts("invalid")`.
*   CLI prints `"overflow"` specifically when inputs are valid but helper returns `None` (Mode 1).
*   Helper computes `99 - value.abs()` exactly for Mode 0.
