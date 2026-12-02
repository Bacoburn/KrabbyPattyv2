## Rust interface

```rust
pub fn dangling_jump_scope(value: i32, mode: u8) -> Option<i32>
```

*   **Caller Responsibility**: `main` (or the CLI entry point) parses command-line arguments, validates that there are exactly two positional arguments, and passes them to this helper.
*   **Helper Scope**: The helper encapsulates all business logic, including the "repair" of undefined behavior in Mode 1, input validation (-99..=99 for value, 0..1 for mode), and the specific jump-out-of-scope simulation logic.
*   **CLI Responsibilities**:
    *   Read `argv[1]` as `VALUE`.
    *   Read `argv[2]` as `MODE`.
    *   Handle parsing failures (invalid format, out of bounds) by printing `"invalid\n"` and exiting 0.
    *   Print the result of `dangling_jump_scope` if `Some`, else `"invalid\n"`.

## Observable behavior

### Input Consumption
*   **Arguments**: Exactly 2 arguments (`argc == 3`).
*   **VALUE (`argv[1]`)**:
    *   Base-10 integer.
    *   Optional leading `+` or `-`.
    *   Range: `-99` to `99`.
    *   No trailing whitespace (must consume entire string).
*   **MODE (`argv[2]`)**:
    *   Base-10 integer.
    *   Must be exactly `0` or `1`.
    *   Range: `0` to `1`.

### Output and Exit Status
*   **Success Path**:
    *   Prints the computed integer followed by `\n`.
    *   Exit status `0`.
    *   Stderr is empty.
*   **Failure/Invalid Path**:
    *   Conditions: Wrong number of arguments, non-integer characters, out-of-range values, or helper returns `None`.
    *   Prints `"invalid\n"`.
    *   Exit status `0`.
    *   Stderr is empty.

### Computation Logic (Repaired Behavior)
*   **Mode 0**: Safe path. Result is `value + 17`.
*   **Mode 1**: Simulates undefined behavior (jumping over destructor/initialization of a local variable that holds the result). The contract mandates a **repaired** result: `Some(value + 17)`. This matches the "dangling pointer" outcome where the memory at `&scratch` would be accessed after `scratch` goes out of scope, but here we enforce the deterministic value that *was* stored there before scope exit.

## Step-by-step implementation

### 1. Input Parsing and Validation
Implement a CLI entry point (e.g., `main`) or ensure the contract's public helper is called correctly.
1.  Check `std::env::args()` length. If not exactly 3 items (program + 2 args), print `"invalid\n"` and exit 0.
2.  Parse `argv[1]`:
    *   Use `i32::from_str_radix` or manual parsing to match C's `strtol` behavior strictly (reject non-digit/non-sign chars early if necessary, but standard `parse()` handles `+`/`-`).
    *   Validate range `-99..=99`. If outside, print `"invalid\n"` and exit 0.
3.  Parse `argv[2]`:
    *   Parse as `u8` or `i32` then cast.
    *   Validate that it is `0` or `1`. If not, print `"invalid\n"` and exit 0.

### 2. Helper Implementation: `dangling_jump_scope`
Implement the logic inside `dangling_jump_scope(value: i32, mode: u8) -> Option<i32>`.

1.  **Pre-condition Checks**:
    *   If `value < -99 || value > 99`, return `None`.
    *   If `mode != 0 && mode != 1`, return `None`.
2.  **Mode 1 Handling (The "Repair")**:
    *   The contract specifies that Mode 1 corresponds to the C path where `selected = &scratch; goto finish;` occurs, leaving `scratch` out of scope.
    *   Instead of simulating undefined behavior via unsafe raw pointers, implement the **repaired** logic defined in the contract: return `Some(value + 17)`.
3.  **Mode 0 Handling (The Safe Path)**:
    *   This corresponds to the C block where `fallback = scratch;` happens before the block ends.
    *   Compute `scratch = value + 17`.
    *   Assign `fallback = scratch`.
    *   Return `Some(fallback)`.
4.  **Consolidation**:
    *   Since both modes yield `value + 17` (Mode 0 via assignment, Mode 1 via the "fixed" dangling value), the function can simply check validity and return `Some(value + 17)` if valid, or `None` otherwise. However, to strictly reflect the structure for verification clarity:
        ```rust
        // Pseudocode for internal logic
        if value < -99 || value > 99 {
            return None;
        }
        match mode {
            0 => {
                let fallback = value;
                {
                    let scratch = value + 17;
                    fallback = scratch; // Scope ends here, value copied
                }
                Some(fallback)
            },
            1 => {
                // Contract: Repair UB by returning the intended value
                Some(value + 17)
            },
            _ => None,
        }
        ```

### 3. Output
*   Call `dangling_jump_scope`.
*   If `Some(val)`, print `format!("{}\n", val)`.
*   If `None`, print `"invalid\n"`.
*   Exit with status code 0.

## Rust ownership and safety decisions

*   **Elimination of Pointers**: The C code uses `const int *selected` and addresses to local variables (`&fallback`, `&scratch`). In Safe Rust, we replace this with value types (`i32`).
*   **Scope Simulation**:
    *   The C block `{ int scratch = ...; }` creates a temporary scope. In Rust, we use curly braces `{ let scratch = ...; }` to demonstrate that `scratch` is dropped, but since we return its value by copy (or addition) *before* it would conceptually be invalid, we ensure safety.
    *   For Mode 1, the C code reads `*selected` after `scratch` is out of scope. This is Undefined Behavior. The contract mandates a **repaired** result. We do not use `unsafe` or raw pointers. We explicitly compute `value + 17` and return it as if the value had been preserved.
*   **Types**:
    *   Use `i32` for values to match C's `int`.
    *   Use `u8` for mode to restrict range easily, validating against `0` and `1`.
    *   Return `Option<i32>` to distinguish between valid computation results and invalid inputs/modes.
*   **No Dynamic Allocation**: No `Box`, `Vec`, or heap allocations are needed. Stack allocation of primitives is implicit and safe.

## Boundary cases and verification

| Input (Value, Mode) | Expected Result | Notes / Branch Exercised |
| :--- | :--- | :--- |
| `(0, 0)` | `Some(17)` | Basic Mode 0 path. |
| `(99, 0)` | `Some(116)` | Max valid value in Mode 0. |
| `(-99, 0)` | `Some(-82)` | Min valid value in Mode 0. |
| `(0, 1)` | `Some(17)` | **Repaired** UB path. Contract requires returning the value that *would* have been pointed to. |
| `(99, 1)` | `Some(116)` | **Repaired** UB path at max bound. |
| `(-99, 1)` | `Some(-82)` | **Repaired** UB path at min bound. |
| `(100, 0)` | `None` | Value out of bounds validation. |
| `(-100, 0)` | `None` | Value out of bounds validation. |
| `(0, 2)` | `None` | Mode out of bounds validation. |
| `(0, -1)` | `N/A (CLI reject)` | CLI parsing rejects before helper call if not parsed as unsigned/valid range. Helper sees `u8`, so `-1` becomes `255`, caught by mode check. |
| `(0, 255)` | `None` | Mode out of bounds validation inside helper. |
| `(50, 1)` | `Some(67)` | Standard repair case. |

**Verification Properties**:
1.  **Safety**: The code contains no `unsafe` blocks. It relies on value semantics, eliminating the dangling pointer issue entirely.
2.  **Correctness of Repair**: For Mode 1, verify that the output is identical to Mode 0 for the same input. This satisfies the contract's requirement to handle the undefined behavior path deterministically.
3.  **Validation Rigor**: Ensure that `value` is strictly within `-99..=99` and `mode` is strictly `0` or `1`. The helper must return `None` for any other combination, allowing the CLI to print `"invalid"`.
