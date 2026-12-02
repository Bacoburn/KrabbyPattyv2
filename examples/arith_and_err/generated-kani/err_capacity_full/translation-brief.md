## Rust interface

**Public API (crate root):**

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    Full,
}

pub fn err_capacity_full(value: i32, mode: u8) -> Result<i32, Error>
```

**Call Structure:**
- `main` parses CLI arguments.
- `main` calls `err_capacity_full`.
- Parsing/Validation belongs in `main`.
- Computation/Synchronization logic (the queue push simulation) belongs inside `err_capacity_full`.
- Output belongs in `main` based on the `Result<i32, Error>` return value.

**Kani Usage:**
The proof harness calls `err_capacity_full` directly with arbitrary `i32` and `u8` values to verify safety properties (no UB) and logical correctness relative to the contract, bypassing CLI parsing.

## Observable behavior

**Input Consumption:**
- Reads exactly two command-line arguments: `VALUE` and `MODE`.
- `VALUE`: Base-10 integer, optional leading `+` or `-`, no whitespace. Range checked against `-99..=99`.
- `MODE`: Base-10 integer, optional leading `+` or `-`, no whitespace. Only `0` or `1` are valid modes.
- Argument count must be exactly 3 (`argc == 3`). If fewer, more, or malformed arguments exist, the program exits successfully (status 0) after printing `invalid\n`.

**Output:**
- **Success (`Ok(val)`):** Prints `<val>\n` to stdout. Exit status 0.
- **`Err(Error::Full)`:** Prints `full\n` to stdout. Exit status 0.
- **`Err(Error::InvalidInput)`:** Prints `invalid\n` to stdout. Exit status 0.
- **stderr:** Always empty.

**Boundary/Defaults:**
- No default values for missing args; missing args trigger `invalid`.
- Trailing data in arguments (e.g., "12a") triggers `invalid` via `strtol` end-pointer check.
- Values outside `-99..=99` for VALUE or not 0/1 for MODE trigger `invalid`.

## Step-by-step implementation

1.  **Define Types:**
    - Create `pub enum Error { InvalidInput, Full }` with `Debug`, `PartialEq`, `Eq` derives.

2.  **Implement `err_capacity_full` Helper:**
    - **Signature:** `pub fn err_capacity_full(value: i32, mode: u8) -> Result<i32, Error>`
    - **Step 2a: Validate Inputs (Guard):**
        - Check if `value` is outside `-99..=99`. If so, return `Err(Error::InvalidInput)`.
        - Check if `mode != 0 && mode != 1`. If so, return `Err(Error::InvalidInput)`.
        - *Note:* Contract requires this guard *before* computation. The C code performs validation in `main` via `parse_arg`, but the Rust helper must be robust for direct Kani calls too.

    - **Step 2b: Simulate Queue Logic (Mode Dependent):**
        - Initialize internal state simulating `struct queue`.
        - Since the contract implies a "full array" check, use a fixed-size buffer or explicit capacity check logic.
        - The C code initializes `queue.items` with `value` and `value + 1`, and sets `len` based on mode.
        - **Mode 0:** `len = 1`. Items: `[value, <uninitialized>]`. Push `value + 2`. Result is the last item in the queue.
        - **Mode 1:** `len = 2`. Items: `[value, value + 1]`. Capacity is full (size 2).

    - **Step 2c: Apply Contract Logic for Return Value:**
        - Check if capacity is exceeded *before* effectively "appending".
        - The contract says: "Ignored error. Appending to a full array fails... caller reports the previous last element as the new one." AND "Mode 1 returns `Err(Error::Full)`."
        - Let's trace C `compute` for Mode 0:
            - `queue.len` starts at 1.
            - `push` checks `len == 2`. It is not 2, so it proceeds.
            - `items[1] = value + 2`. `len` becomes 2.
            - Returns `items[len - 1]` which is `items[1]`, i.e., `value + 2`.
        - Let's trace C `compute` for Mode 1:
            - `queue.len` starts at 2.
            - `push` checks `len == 2`. It IS 2, returns `-1`.
            - `compute` ignores the return value of `push`.
            - Returns `items[len - 1]` which is `items[1]`, i.e., `value + 1`.
        - **Wait, the Contract says:** "Mode 0 returns `Ok(value + 2)`" and "Mode 1 returns `Err(Error::Full)`".
        - The C code has undefined behavior for Mode 1 if we strictly follow array access after a failed push where `len` wasn't updated? No, `push` returned early, `items` wasn't modified. `queue.items[1]` is still `value + 1`. So C returns `value + 1`.
        - However, the **Contract** explicitly overrides this: "Mode 1 returns `Err(Error::Full)`". This is a repair of the bug/behavior described in `contract.md`. The prompt states: "If the contract defines a repaired result for a path where C has undefined behavior, use that result." Even if C doesn't technically UB here (it just ignores the error), the Contract mandates the Error return.
        - Therefore:
            - If Mode 1: Return `Err(Error::Full)`.
            - If Mode 0: Return `Ok(value + 2)`.

    - **Refined Implementation Logic for Helper:**
        ```rust
        if value < -99 || value > 99 { return Err(Error::InvalidInput); }
        if mode != 0 && mode != 1 { return Err(Error::InvalidInput); }
        
        if mode == 0 {
            // Capacity check: initial len is 1, cap is 2. Adding one more fits.
            Ok(value + 2)
        } else {
            // Mode 1: initial len is 2. Full.
            Err(Error::Full)
        }
        ```

3.  **Implement `main`:**
    - Parse `argv[1]` and `argv[2]`.
    - Use `i32::from_str_radix` or custom parsing to match C's `parse_arg` strictness (optional sign, base 10, no trailing chars).
    - **Validation:**
        - Check `argc == 3`. If not, print `invalid\n`, exit 0.
        - Parse `VALUE`: Must be in `-99..=99`. If fail, print `invalid\n`, exit 0.
        - Parse `MODE`: Must be `0` or `1`. If fail, print `invalid\n`, exit 0.
    - **Call Helper:** `let result = err_capacity_full(value, mode);`
    - **Output:**
        - `Ok(val)` -> `println!("{}", val);`
        - `Err(Error::Full)` -> `println!("full");`
        - `Err(Error::InvalidInput)` -> `println!("invalid");`
    - Exit with status 0.

4.  **Parsing Details (CLI):**
    - The C `parse_arg` uses `strtol`. It allows `+` or `-` at start, then digits, then `\0`.
    - In Rust:
        ```rust
        fn parse_strict_i32(s: &str) -> Option<i32> {
            if s.is_empty() { return None; }
            // Check for optional sign
            let chars: Vec<char> = s.chars().collect();
            let start_idx = if chars[0] == '+' || chars[0] == '-' { 1 } else { 0 };
            if start_idx >= s.len() { return None; } // Sign only
            if !chars[start_idx..].iter().all(|c| c.is_ascii_digit()) { return None; }
            
            let val: i32 = s[start_idx..].parse().ok()?; // Parse digits
            
            // Check range -99 to 99
            if val < -99 || val > 99 { return None; }
            Some(val)
        }
        
        fn parse_mode(s: &str) -> Option<u8> {
            // Similar strict parsing, but restrict result to 0 or 1.
            let val = parse_strict_i32(s)?;
            if val == 0 || val == 1 { Some(val as u8) } else { None }
        }
        ```

## Rust ownership and safety decisions

- **No Heap Allocations:** The C code uses stack-based `struct queue`. The Rust helper uses no allocations.
- **No Pointers/Borrows:** The logic is purely arithmetic and conditional. We avoid raw pointers entirely.
- **Signed Conversions:** `value` is `i32`. Arithmetic `value + 2` does not overflow for valid inputs (`-99..=99`). Max value `101`, Min `-97`. Safe in `i32`.
- **Type Safety:** `mode` is `u8`. Converted to boolean logic or explicit checks. No unsafe casts.
- **Error Representation:** `Result<i32, Error>` explicitly models the success/failure state required by the contract. `Full` and `InvalidInput` are distinct enums.
- **Trait Imports:** `std::fmt::Debug`, `std::cmp::PartialEq`, `std::cmp::Eq`.

## Boundary cases and verification

**Representative Inputs & Branches:**

1.  **Valid Mode 0 (Success):**
    - Input: `10 0`
    - Parse: `value=10`, `mode=0`.
    - Helper: `mode==0` -> `Ok(12)`.
    - Output: `12\n`.
    - Branch: Mode 0 check, Capacity full check (passes).

2.  **Valid Mode 1 (Full Error):**
    - Input: `10 1`
    - Parse: `value=10`, `mode=1`.
    - Helper: `mode!=0` -> `Err(Full)`.
    - Output: `full\n`.
    - Branch: Mode 1 check.

3.  **Edge Value Lower Bound:**
    - Input: `-99 0`
    - Parse: `value=-99`, `mode=0`.
    - Helper: `Ok(-97)`.
    - Output: `-97\n`.

4.  **Edge Value Upper Bound:**
    - Input: `99 0`
    - Parse: `value=99`, `mode=0`.
    - Helper: `Ok(101)`.
    - Output: `101\n`.

5.  **Out of Range Value (Too Low):**
    - Input: `-100 0`
    - Parse: Fails range check (`-99..=99`).
    - Output: `invalid\n`.

6.  **Out of Range Value (Too High):**
    - Input: `100 0`
    - Parse: Fails range check.
    - Output: `invalid\n`.

7.  **Invalid Mode:**
    - Input: `10 2`
    - Parse: Fails mode check (`!= 0 && != 1`).
    - Output: `invalid\n`.

8.  **Malformed Input (Non-digit):**
    - Input: `abc 0`
    - Parse: Fails digit check.
    - Output: `invalid\n`.

9.  **Trailing Data:**
    - Input: `10a 0`
    - Parse: Fails trailing char check.
    - Output: `invalid\n`.

10. **Missing Arguments:**
    - Input: `10`
    - Check: `argc != 3`.
    - Output: `invalid\n`.

11. **Zero Value:**
    - Input: `0 0`
    - Helper: `Ok(2)`.
    - Output: `2\n`.

12. **Negative Mode (Invalid):**
    - Input: `10 -1`
    - Parse: `-1` is not 0 or 1.
    - Output: `invalid\n`.

**Verification Properties:**
- The helper must return `Ok(value + 2)` for all valid `value` in mode 0, regardless of magnitude (within `-99..=99`).
- The helper must return `Err(Full)` for all valid `value` in mode 1.
- The helper must return `Err(InvalidInput)` for any `value` outside range or invalid `mode`.
- CLI parsing must strictly enforce the C-like behavior (no implicit defaults, strict termination).
