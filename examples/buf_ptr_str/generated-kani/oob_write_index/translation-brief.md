## Rust interface

The contract exposes a single public helper at the crate root.

```rust
pub fn oob_write_index(value: i32, mode: u8) -> Option<i32>
```

`main` (or `src/main.rs`) must call `oob_write_index`.
- **Parsing**: CLI argument parsing occurs in `main`.
- **Validation**: Rejection of out-of-bounds `value` (`-99..=99`) and invalid `mode` (non-0/1) occurs inside `oob_write_index` *before* computation.
- **Computation**: The array mutation and sum logic resides in `oob_write_index`.
- **Output**: Formatting and printing occur in `main` based on the `Option<i32>` result from the helper.

## Observable behavior

**Input Consumption**:
- Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
- **Format**: Base-10 integers with optional leading `+` or `-`. No whitespace inside the number.
- **Parsing Rules**: 
  - Must contain at least one digit.
  - `strtol` equivalent must parse successfully (`endptr != start`).
  - Resulting integer must fit in `i32`.
  - Argument 1 (`value`) must be in `-99..=99`.
  - Argument 2 (`mode`) must be in `0..=1`.
- **EOF/Trailing Data**: If extra arguments exist (`argc != 3`), or if the string contains trailing non-null characters after the number (checked by C's `*end != '\0'`), it is invalid.

**Output**:
- **Success**: Prints the resulting integer followed by `\n`.
- **Failure/Invalid Input**: Prints `invalid\n`.
- **Exit Status**: Always `0`.
- **Stderr**: Empty for all paths.

**Specific Paths**:
- `value` outside `-99..=99`: Returns `None` from helper -> prints `invalid`.
- `mode` not `0` or `1`: Returns `None` from helper -> prints `invalid`.
- `mode == 0`: Computes sum, returns `Some(sum)`.
- `mode == 1`: Contract specifies `None` (repaired UB). Prints `invalid`.

## Step-by-step implementation

1. **Parse CLI Arguments in `main`**:
   - Check `env::args().count() != 3`. If true, print `invalid\n`, exit 0.
   - Retrieve `argv[1]` and `argv[2]` as strings (`&str`).
   - Implement a validation/parsing helper or inline logic that mirrors `parse_arg`:
     - Validate first char is digit, `+`, or `-`.
     - Parse the string using `i32::from_str` or manual parsing with range checks.
     - Check if the entire string was consumed (no trailing garbage). *Note: `i32::from_str` does not allow trailing chars. To mimic C's `strtol` strictly, one might need to check for extra characters if strict equivalence is required, but usually `i32::from_str`'s failure on trailing chars satisfies the "invalid" requirement for most CLI contracts unless specific trailing garbage handling is defined. Given the C code checks `*end != '\0'`, any trailing char makes it invalid. `i32::from_str` returns `Err` for trailing chars, which aligns.*
     - Verify range: `-99 <= value <= 99`. If not, print `invalid\n`, exit 0.
     - Verify range: `0 <= mode <= 1`. If not, print `invalid\n`, exit 0.
   - Pass valid `value: i32` and `mode: u8` to the helper.

2. **Implement `oob_write_index`**:
   - **Input Validation**: 
     - The prompt states: "reject values outside `-99..=99` and modes other than `0` or `1` with `None` before doing any computation."
     - Check `if value < -99 || value > 99 { return None; }`.
     - Check `if mode != 0 && mode != 1 { return None; }`.
   - **Mode 0 Logic**:
     - Create array: `let mut readings = [2, 4, 6];`
     - Calculate index: `const INDEX: usize = 1;`
     - Mutate: Use `.get_mut(index).ok_or(())?` or direct indexing if bounds are known. The contract says "Select the element with `.get_mut(index)` before assigning".
       ```rust
       let elem = readings.get_mut(1).unwrap(); // Safe because index 1 is valid for len 3
       *elem = value;
       ```
     - Compute sum: `readings.iter().sum::<i32>()`. This equals `2 + value + 6` = `value + 8`.
     - Return `Some(sum)`.
   - **Mode 1 Logic**:
     - Contract specifies "returns `None`" for mode 1 to repair UB.
     - Do NOT attempt index 3 access. Just return `None`.

3. **Output in `main`**:
   - Call `let result = oob_write_index(value, mode);`.
   - `match result { Some(val) => println!("{}", val), None => println!("invalid") }`.
   - Exit with status 0.

## Rust ownership and safety decisions

- **Array Storage**: `readings` is a stack-allocated array `[i32; 3]`. No heap allocation required.
- **Mutation**: 
  - C modifies the array in place: `readings[index] = value`.
  - Rust must use `let mut readings = [2, 4, 6];`.
  - **Safe Access**: The contract explicitly requires using `.get_mut(index)`. This returns `Option<&mut i32>`. 
    - For mode 0 (index 1), it will succeed. Unwrap or match on `Some`.
    - For mode 1, accessing index 3 in a size-3 array is out-of-bounds. In Rust, this panics if done with `[]` or `get_mut`. The contract repairs this to return `None`, so we must *not* call `.get_mut(3)`. Instead, we handle the mode check earlier or map the result of `.get_mut` if we were dynamically calculating it. Since mode 1 is forced to `None`, we simply skip the array logic for mode 1.
- **Type Conversions**: 
  - `mode` is `u8`. Comparison with `0` and `1` is safe.
  - `value` is `i32`. Arithmetic `value + 8` can overflow if `value > 99`, but we reject `> 99` first. Max sum is `99 + 8 = 107`, well within `i32`. Min sum is `-99 + 8 = -91`, well within `i32`. No overflow checks needed for the valid path.
- **Bounds Checking**: 
  - The contract requires explicit validation of `value` and `mode` *before* computation. This prevents the verifier from triggering UB in the helper or accessing invalid modes.
  - `.get_mut(1)` is safe by construction.

## Boundary cases and verification

- **Mode 0, value=0**: 
  - Input: `0 0`.
  - Array: `[2, 0, 6]`. Sum: `8`.
  - Output: `8\n`.
  - Branch: Mode check passes, index 1 access succeeds.
- **Mode 0, value=99** (Max Valid):
  - Input: `99 0`.
  - Array: `[2, 99, 6]`. Sum: `107`.
  - Output: `107\n`.
- **Mode 0, value=-99** (Min Valid):
  - Input: `-99 0`.
  - Array: `[2, -99, 6]`. Sum: `-91`.
  - Output: `-91\n`.
- **Mode 1** (Repaired UB):
  - Input: `5 1`.
  - Validation passes (`mode` is 0 or 1).
  - Helper returns `None` immediately per contract.
  - Output: `invalid\n`.
  - *Note*: C code has UB here. Rust repairs it to safe failure.
- **Value Out of Bounds (High)**:
  - Input: `100 0`.
  - Validation in helper returns `None`.
  - Output: `invalid\n`.
- **Value Out of Bounds (Low)**:
  - Input: `-100 0`.
  - Validation in helper returns `None`.
  - Output: `invalid\n`.
- **Invalid Mode**:
  - Input: `5 2`.
  - Validation in helper returns `None`.
  - Output: `invalid\n`.
- **Non-Numeric Input**:
  - Input: `abc 0`.
  - Parsing fails in main.
  - Output: `invalid\n`.
- **Extra Arguments**:
  - Input: `5 0 extra`.
  - Arg count check fails in main.
  - Output: `invalid\n`.
