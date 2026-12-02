## Rust interface

The crate root must expose exactly one public function:

```rust
pub fn ovf_midpoint(value: i32, mode: u8) -> Option<i32>
```

**Caller responsibilities:**
- `main` (or equivalent CLI entry point) parses command-line arguments, validates them against the contract limits (`value` in `-99..=99`, `mode` in `0..=1`), and calls `ovf_midpoint`.
- **Parsing**: Handled in `main`. The contract requires reading exactly two base-10 integers.
- **Computation**: Handled inside `ovf_midpoint`.
- **Synchronization**: None required (standalone single-threaded).
- **Output**: Handled in `main` via `println!`.

## Observable behavior

**Input Consumption:**
- Reads exactly two arguments from `argv[1]` and `argv[2]`.
- Arguments must be valid base-10 integers with an optional leading `+` or `-`.
- No whitespace is allowed before, between, or after the digits within the token.
- Leading zeros are permitted by standard `strtol`/`i32::from_str` behavior, but the *value* must fit within the range checks defined below.

**Validation & Exit Statuses:**
1. **Argument Count**: If `argc != 3`, print `"invalid\n"` and exit with status `0`.
2. **Syntax/Range Check**: If either argument fails parsing (non-digit characters other than leading sign, empty string, overflow of `i64` during parse, or value outside specific bounds), print `"invalid\n"` and exit with status `0`.
   - `value` bound: `-99..=99`.
   - `mode` bound: `0..=1`.
3. **Helper Result `None`**: If arguments are valid but `ovf_midpoint` returns `None`, print `"overflow\n"` and exit with status `0`.
4. **Success**: Print the resulting integer followed by a newline (`"%d\n"`) and exit with status `0`.
5. **Error Handling**: `stderr` must remain empty. All errors result in exit code `0`.

**Undefined Behavior Repair (Mode 1):**
- The C code performs `INT32_MAX - abs(value) - 2`, then adds 2, then divides by 2.
- For Mode 1, the contract specifies the repaired logic: `Some(i32::MAX - value.abs() - 1)`.
- This avoids the undefined behavior of subtracting from `i32::MAX` when `value` is negative (which would cause underflow/overflow in signed arithmetic if not careful, or just logic errors with `abs`). Specifically, `INT32_MAX - abs(value)` is safe for `value >= 0`. If `value < 0`, `abs(value)` is positive. The C code's `left` calculation is technically well-defined in C for `int` unless `value` is `INT32_MIN` (which is excluded by the `-99..=99` range), but the contract defines a specific repair path.

## Step-by-step implementation

1. **Main Function Setup**:
   - Import `std::env::args`.
   - Check `args.len() != 4`. If true, print `"invalid"` and exit.
   - Extract `argv[1]` as `value_str` and `argv[2]` as `mode_str`.

2. **Parsing `value`**:
   - Parse `value_str` to `i32`.
   - **Strict Parsing**: Use `value_str.parse::<i64>()` or `i32::from_str_radix` with checks. The C code uses `strtol`. We must replicate the syntactic constraints: optional sign, digits only, no trailing garbage.
   - Check if parsing fails (invalid characters, empty). If fail, print `"invalid"` and exit.
   - Let parsed `i64_val` be the result.
   - Check range: `-99 <= i64_val <= 99`. If out of bounds, print `"invalid"` and exit.
   - Convert to `i32`: `value = i64_val as i32`.

3. **Parsing `mode`**:
   - Parse `mode_str` to `i32` (or `u8` directly if safe).
   - Check syntactic validity (optional sign, digits only, no trailing garbage). If fail, print `"invalid"` and exit.
   - Let parsed `i64_mode` be the result.
   - Check range: `0 <= i64_mode <= 1`. If out of bounds, print `"invalid"` and exit.
   - Convert to `u8`: `mode = i64_mode as u8`.

4. **Call Helper**:
   - Call `result = ovf_midpoint(value, mode)`.

5. **Output**:
   - If `result.is_none()`, print `"overflow"`.
   - If `result.is_some()`, print `"{:?}", result.unwrap()` (or similar formatting).
   - Ensure newline is present in both cases.

6. **Helper Implementation (`ovf_midpoint`)**:
   - **Guard Check**:
     - If `value` is outside `-99..=99`, return `None`. *Note: The contract says "Inside the helper, return None for any value outside...". While main validates this, the verifier calls it directly. We must enforce this guard inside the function.*
     - If `mode != 0 && mode != 1`, return `None`.
   - **Mode 0 Logic**:
     - Return `Some(value + 1)`.
     - *Note on Widen*: The contract says "Widen both endpoints to i64 before adding." This applies primarily to Mode 1's complex calculation. For Mode 0, `value` is small (`-99..=99`), so `value + 1` never overflows `i32`. However, to strictly follow the instruction "Widen... then divide", we interpret the contract as defining the *repair logic* for Mode 1. For Mode 0, simple addition is safe and matches `i32::MAX - value.abs() - 1` if we consider the midpoint concept? No, Mode 0 is explicitly `value + 1`. Let's stick to the explicit instruction: "Mode 0 returns Some(value + 1)."
   - **Mode 1 Logic (Repaired)**:
     - The contract defines: `Some(i32::MAX - value.abs() - 1)`.
     - Step 1: Compute `abs_val = value.unsigned_abs()` or `value.abs()`? `value` is in `-99..=99`, so `value.abs()` is safe in `i32`.
     - Step 2: Widen to `i64`. Let `val_64 = value as i64`.
     - Step 3: The contract says "Widen both endpoints... Divide with truncation toward zero and check the final conversion". This specific phrasing seems to describe a *general* midpoint calculation `(a+b)/2`. However, for Mode 1, it explicitly defines the result as `i32::MAX - value.abs() - 1`.
     - Let's trace the "buggy" C logic vs Repair:
       - C `left = INT32_MAX - abs(value) - 2`.
       - C `right = left + 2` => `INT32_MAX - abs(value)`.
       - C `return (left + right) / 2` => `(2 * INT32_MAX - 2*abs(value)) / 2` = `INT32_MAX - abs(value)`.
       - The contract says the repair is `i32::MAX - value.abs() - 1`.
       - Why the `-1`? The contract states: "Mode 1 returns Some(i32::MAX - value.abs() - 1)." I must follow this explicit return value, not derive it from a midpoint formula.
     - Implementation:
       ```rust
       let abs_val = value.unsigned_abs(); // Returns u32
       // We need to compute i32::MAX - (i32)abs_val - 1.
       // Widen to i64 to be safe, though with value in -99..=99 it's not strictly necessary for overflow, 
       // but the contract demands widening.
       let left_i64 = i32::MAX as i64;
       let right_part = left_i64 - (abs_val as i64) - 1;
       
       // Check final conversion to i32? 
       // Since value is small, right_part will be close to INT32_MAX, well within i32 range.
       // But we must check bounds generally if the helper is used with larger inputs (though guard prevents it).
       // The guard ensures value in -99..=99. 
       // max result: 1099511627775 (if value=-99) -> fits in i32.
       // min result: 1099511627675 (if value=99) -> fits in i32.
       
       if right_part < i32::MIN as i64 || right_part > i32::MAX as i64 {
           return None; // Should not happen with guard, but good practice for "check conversion"
       }
       
       Some(right_part as i32)
       ```
     - *Correction*: The contract says "Widen both endpoints to i64 before adding. Divide with truncation toward zero...". This sentence likely refers to the *original intent* of the code (computing a midpoint) or is a general constraint for how arithmetic *should* be done safely. However, it *explicitly* lists Mode 1's return as `Some(i32::MAX - value.abs() - 1)`. I will implement the explicit formula for Mode 1.

## Rust ownership and safety decisions

- **Pointers/Borrows**: Not applicable in safe Rust. `argv` is accessed via iterator or index, not raw pointers.
- **Allocations**: None required beyond standard string buffers from `env::args()`.
- **Ownership**: `String`s from `args` are owned by the `Args` iterator. We clone or convert to slices for parsing.
- **Initialization**: Local variables must be initialized before use. `value` and `mode` are parsed into `i32/u8`.
- **Signed Conversions**:
  - `value` is `i32`. `abs(value)` returns `i32`. For `i32::MIN`, `abs` panics in debug or wraps in release (UB in C, panic/overflow in Rust). Since range is `-99..=99`, this is safe. Using `unsigned_abs()` is safer and clearer for the arithmetic width.
  - Casting `i64` to `i32` must be checked against bounds if inputs were larger, but the guard ensures safety.
- **Intentional Wrapping**: None. We use checked arithmetic or widen to `i64` where specified. The contract prohibits overflow (returns `None`).

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0**:
    - Input: `10 0`
    - Expected: `Some(11)` -> stdout: `11\n`
    - Branch: `mode == 0`.

2.  **Valid Mode 1 (Positive Value)**:
    - Input: `10 1`
    - Expected: `i32::MAX - 10 - 1` = `2147483637` -> stdout: `2147483637\n`
    - Branch: `mode == 1`.

3.  **Valid Mode 1 (Negative Value)**:
    - Input: `-50 1`
    - Expected: `i32::MAX - 50 - 1` = `2147483597` -> stdout: `2147483597\n`
    - Branch: `mode == 1`, `abs(-50) == 50`.

4.  **Mode 0 Edge (Max Value)**:
    - Input: `99 0`
    - Expected: `100` -> stdout: `100\n`

5.  **Mode 1 Edge (Min Value in Range)**:
    - Input: `-99 1`
    - Expected: `i32::MAX - 99 - 1` -> stdout: `2147483528\n`

6.  **Invalid Mode**:
    - Input: `50 2`
    - Expected: `invalid\n`
    - Branch: `mode > 1`.

7.  **Out of Range Value**:
    - Input: `100 0`
    - Expected: `invalid\n`
    - Branch: `value > 99`.

8.  **Non-Integer Syntax**:
    - Input: `abc 0`
    - Expected: `invalid\n`
    - Branch: Parse failure.

9.  **Trailing Whitespace/Garbage**:
    - Input: `10a 0`
    - Expected: `invalid\n`
    - Branch: `strtol`/`parse` detects non-digit after number.

10. **Empty Argument**:
    - Input: `"" 0` (if possible via args) or just missing arg count.
    - If `argv[1]` is empty string: Parse failure -> `invalid\n`.

**Verification Properties:**
- The helper must return `None` for `value=100` even if called directly, satisfying the "guard before computing" requirement.
- The helper must return `None` for `mode=2` even if called directly.
- Stderr is never written to.
- Exit code is always `0`.
