## Rust interface

**Public API (Crate Root):**
```rust
/// Simulates a null allocation failure scenario.
/// - Mode 0: Returns `Some(value - 3)`.
/// - Mode 1: Returns `None` (simulating allocation failure).
/// Rejects values outside `-99..=99` and modes other than `0` or `1`.
pub fn null_allocation_failure(value: i32, mode: u8) -> Option<i32> {
    // Implementation required
}
```

**Entry Point (`main`):**
- Located in `src/main.rs` (or equivalent binary entry point).
- Calls `null_allocation_failure` parsing CLI args.
- Prints result to `stdout`.

**Responsibility Breakdown:**
1. **Parsing**: `main` handles CLI argument parsing, validation of range `-99..=99` for value and `0..=1` for mode.
2. **Computation/Logic**: `null_allocation_failure` handles the logic. It must explicitly model the "allocation" (conceptual) and check for failure (mode 1).
3. **Synchronization**: None required. Single-threaded.
4. **Output**: `main` handles formatting. If `Option` is `Some`, print integer + `\n`. If `None` or invalid input, print `invalid` + `\n`.

## Observable behavior

**Input Consumption:**
- **Arguments**: Expects exactly 2 command-line arguments (`argv[1]`, `argv[2]`).
- **Format**: Base-10 integers. Optional leading `+` or `-`. No whitespace inside the number.
- **Validation**:
    - If `argc != 3`, print `invalid\n` and exit 0.
    - If parsing fails (non-digit, out of range), print `invalid\n` and exit 0.
    - Value must be in `-99..=99`.
    - Mode must be `0` or `1`.

**Output:**
- **Success Path**: Prints the integer result followed by `\n`.
    - Mode 0: `Some(value - 3)` printed as decimal.
- **Failure Paths**:
    - Invalid args: `invalid\n`.
    - Mode 1 (simulated alloc failure): `invalid\n` (because result is `None`).
- **Exit Status**: Always `0` on success or invalid input handling.
- **Stderr**: Always empty.

**Edge Cases:**
- Empty strings for args: Parsed as invalid/zero depending on strictness, but `i32::from_str` or manual parsing will handle leading signs. Contract implies strict digit/sign validation similar to C's `strtol` check for initial char.
- Trailing whitespace in CLI: `std::env::args()` splits by whitespace, so args are trimmed of surrounding shell whitespace. Internal spaces cause parse failure.
- Large numbers/overflow: Handled by range checks `-99..=99`.

## Step-by-step implementation

1. **CLI Argument Extraction**:
   - Use `std::env::args()`.
   - Check length == 3. If not, go to Output `invalid`.
   - Extract `argv[1]` and `argv[2]`.

2. **Parsing `VALUE`**:
   - Use `i32::from_str(&val_str)`.
   - Check if result is `Ok(v)`. If `Err`, go to Output `invalid`.
   - Check range: `if v < -99 || v > 99`. If outside, go to Output `invalid`.

3. **Parsing `MODE`**:
   - Use `u8::from_str(&mode_str)`. Note: `u8` only handles positive or unsigned. The C code uses `strtol` which parses signed, but restricts to 0 or 1.
   - *Correction*: The C code parses mode as an integer, then checks if it's 0 or 1. It allows leading `+`/`-`. However, since valid modes are only 0 and 1, we can parse as `i32` or `i16` then cast to `u8`, or just parse as `u8` if we assume no negative signs for valid inputs. To be safe and match C's permissive parsing (`strtol`), parse as `i32` first.
   - Parse `mode_str` as `i32`. If `Err`, go to Output `invalid`.
   - Check range: `if m < 0 || m > 1`. If outside, go to Output `invalid`.
   - Convert `m` to `u8`.

4. **Call Helper**:
   - Call `null_allocation_failure(value, mode_u8)`.

5. **Output Logic**:
   - Match on result:
     - `Some(val)`: Print `{val}\n`.
     - `None`: Print `invalid\n` (Note: Contract says "Print `invalid` ... for ... `None`").
   - Exit 0.

**Implementation of `null_allocation_failure`:**
1. **Input Validation**:
   - Check if `mode == 1`. If so, return `None` immediately. This models the allocation failure where we do *not* proceed to write/use storage.
   - (Note: The contract says "reject ... modes other than 0 or 1" inside the helper? No, it says "Inside the helper, reject values outside `-99..=99` and modes other than 0 or 1 with `None`". Wait. Let's re-read carefully.
     - *Contract*: "Inside the helper, reject values outside `-99..=99` and modes other than 0 or 1 with `None` before computing the result."
     - *Clarification*: The CLI already validates these ranges. However, the helper must be robust for direct calls ("The verifier may call the helper directly...").
     - So, inside `null_allocation_failure`:
       - If `value < -99 || value > 99`, return `None`.
       - If `mode != 0 && mode != 1`, return `None`.
2. **Logic**:
   - If `mode == 1`: Return `None`. (Simulate the failed allocation by not creating the storage).
   - If `mode == 0`: Compute `value - 3`. Return `Some(value - 3)`.

**Pseudocode for Helper:**
```rust
pub fn null_allocation_failure(value: i32, mode: u8) -> Option<i32> {
    // Contract-required checks for verifier safety
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    // Model allocation failure for mode 1
    if mode == 1 {
        // In C: malloc returns NULL. We don't write to it.
        // Rust equivalent: Return None immediately.
        return None;
    }

    // Mode 0: Valid allocation path
    // In C: malloc succeeds, *storage = value - 3, free(storage), return result.
    let result = value - 3;
    
    // Ownership/Storage: In Rust, `result` is an owned i32 on the stack.
    // No explicit deallocation needed.
    Some(result)
}
```

## Rust ownership and safety decisions

**C Pointer/Allocation Mapping:**
- **C**: `int *storage = malloc(...)`
- **Rust**: We do not need dynamic allocation for a single `i32`. The "allocation failure" is modeled by the conditional logic returning `None` before computing.
- **C**: `*storage = ...; free(storage);`
- **Rust**: `result = value - 3; Some(result)`. The `i32` is copied into the `Option` enum (which is on the stack). No heap allocation occurs, matching the *intention* of the test: Mode 0 succeeds logically, Mode 1 fails logically.

**Safety & Types:**
- Use `i32` for value to match C `int`.
- Use `u8` for mode as per signature.
- `Option<i32>` is the standard way to represent success/failure of a potentially failing operation in Rust.
- **Bounds Checking**: `value - 3` cannot overflow `i32` given the input constraint `-99..=99`. Result range: `-102..=96`. Safe.

**Initialization Rules:**
- The helper must validate inputs *before* using them to satisfy the contract's requirement that it is safe for verifiers to pass invalid values.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0, Normal Range**: `50 0`
    -   Expected: `Some(47)` -> Output `47\n`.
    -   Branch: Helper checks valid value/mode, mode==0 branch, returns Some.

2.  **Valid Mode 1 (Fail)**: `50 1`
    -   Expected: `None` -> Output `invalid\n`.
    -   Branch: Helper checks valid value/mode, mode==1 branch, returns None.

3.  **Edge Value Min**: `-99 0`
    -   Expected: `Some(-102)` -> Output `-102\n`.
    -   Invariant: Lower bound of value check.

4.  **Edge Value Max**: `99 0`
    -   Expected: `Some(96)` -> Output `96\n`.
    -   Invariant: Upper bound of value check.

5.  **Invalid Mode**: `50 2`
    -   Expected: `None` -> Output `invalid\n`.
    -   Branch: Helper rejects mode != 0/1. CLI could also reject, but helper must too for direct calls.

6.  **Out of Range Value**: `100 0`
    -   Expected: `None` -> Output `invalid\n`.
    -   Branch: Helper (or CLI) rejects value > 99.

7.  **Missing Args**: `./prog 50`
    -   Expected: `invalid\n`.
    -   CLI check `argc != 3`.

8.  **Non-numeric Args**: `abc def`
    -   Expected: `invalid\n`.
    -   Parse error.

9.  **Negative Mode**: `50 -1`
    -   Expected: `invalid\n`.
    -   CLI/Helper rejects mode < 0.

**Verification Properties:**
-   **Mode 1 Behavior**: Must *always* return `None`, regardless of the value provided (even if valid). This simulates the UB path where storage is NULL and writing to it would be bad, but here we prevent the write by returning early.
-   **Mode 0 Behavior**: Must always return `Some(value - 3)` if inputs are valid.
-   **Input Validation**: Helper must clamp/reject invalid external ranges to ensure safe translation of the C logic which assumes valid inputs after initial checks, but verifier passes full domain.
