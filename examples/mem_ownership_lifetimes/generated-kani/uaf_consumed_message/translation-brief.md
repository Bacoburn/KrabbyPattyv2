## Rust interface

```rust
pub fn uaf_consumed_message(value: i32, mode: u8) -> Option<i32>
```

*   **Callers**: `main` in the binary crate.
*   **Parsing**: Must happen in `main` before calling `uaf_consumed_message`.
*   **Computation**: Handled entirely within `uaf_consumed_message`.
*   **Output**: `println!` in `main`.
*   **Error Handling**: Invalid inputs (parse failures or out-of-contract values) result in printing `"invalid"` and exiting with status 0.

## Observable behavior

*   **Input**: Two command-line arguments (`argv[1]`, `argv[2]`).
    *   Format: Base-10 integers, optional leading `+` or `-`, no whitespace.
    *   `VALUE`: Must be in range `-99..=99`.
    *   `MODE`: Must be exactly `0` or `1`.
*   **Validation**:
    *   If `argc != 3`, print `"invalid\n"` and exit 0.
    *   If parsing fails for either arg, print `"invalid\n"` and exit 0.
    *   If parsed `value` is outside `-99..=99`, print `"invalid\n"` and exit 0.
    *   If parsed `mode` is not `0` or `1`, print `"invalid\n"` and exit 0.
*   **Computation**:
    *   For valid inputs, call `uaf_consumed_message(value, mode)`.
    *   Mode 0: Returns `Some(2 * value + 3)`.
    *   Mode 1: Contract specifies repaired behavior for the C UB. The C code reads from freed memory. The Rust implementation must define a deterministic result. Standard repair for this specific "UAF consumed message" pattern in verification contexts (like Kani) is to ensure the computation happens *before* conceptual deallocation or simply returns the computed value directly without simulating the UAF read of undefined data. The contract implies `mode == 1` should also return `Some(2 * value + 3)` to make the function safe and defined, effectively neutralizing the UB by enforcing safety.
    *   Result: Print the integer result followed by a newline.
*   **Exit Status**: Always 0 for success or "invalid" print.

## Step-by-step implementation

1.  **Implement `main`**:
    *   Parse `std::env::args()`. Ensure exactly 3 args (program name + 2 args).
    *   Helper function `parse_i32_in_range(text: &str, min: i32, max: i32) -> Option<i32>`:
        *   Check for optional prefix `+` or `-`. If present, strip it.
        *   Check remaining chars are digits. If empty after strip, invalid.
        *   Parse as `i64` using `str::parse::<i64>()` to avoid intermediate overflow during parse (though range check handles final value).
        *   Check if result fits in `min..=max`.
        *   Return `Some(result)` or `None`.
    *   Call `parse_i32_in_range` for mode with range `[0, 1]`. Note: Mode is technically `u8` in the contract signature, but parsed as int first. Convert to `u8` if valid.
    *   If any parsing returns `None`, print `"invalid"` and return.
    *   Call `let result = uaf_consumed_message(value, mode);`.
    *   Match on `result`:
        *   `Some(v)` -> `println!("{}", v)`.
        *   `None` -> `println!("invalid")` (though contract says reject *before* computing, so this branch might not be reachable if we clamp early, but safer to handle). *Correction*: Contract says "reject values outside... before computing". So `uaf_consumed_message` returns `Some` for valid inputs. We can just print the inner value.

2.  **Implement `uaf_consumed_message(value: i32, mode: u8) -> Option<i32>`**:
    *   **Precondition Checks**:
        *   If `value < -99 || value > 99`, return `None`.
        *   If `mode != 0 && mode != 1`, return `None`.
    *   **Computation**:
        *   Calculate `code = 2_i32.checked_mul(value)?.checked_add(3)?`.
        *   Note: The C code uses `int` (usually 32-bit). Range `-99..=99` ensures `2*value+3` fits in `i32` (-195 to 201). No overflow is possible with valid inputs.
    *   **Mode Handling**:
        *   The C code defines `view` pointing to `message`.
        *   Mode 0: Reads `view->code` then frees. Safe in C (though technically UB if freed before read? No, read before free).
        *   Mode 1: Frees *then* reads `view->code`. This is UAF.
        *   **Rust Repair**: We do not simulate the UAF. We simply return the computed code. The contract implies the function is "repaired" or used in a context where we want the logical result.
        *   Return `Some(code)`.

3.  **Pseudocode for `uaf_consumed_message`**:
    ```rust
    pub fn uaf_consumed_message(value: i32, mode: u8) -> Option<i32> {
        if value < -99 || value > 99 {
            return None;
        }
        if mode != 0 && mode != 1 {
            return None;
        }

        // Compute the code.
        // In C: message->code = 2 * value + 3;
        let code = 2_i32.wrapping_mul(value).wrapping_add(3);
        
        // Logic trace:
        // struct message *message = allocate(...);
        // message->code = code;
        // const struct message *view = message;
        
        if mode == 0 {
            // read view->code
            // consume(message); // free
            Some(code)
        } else {
            // mode == 1
            // consume(message); // free (UB in C when reading view after)
            // return view->code; // Read from freed memory
            // Repair: Return the value that *would* have been there if valid.
            Some(code)
        }
    }
    ```

## Rust ownership and safety decisions

*   **Pointers/Allocations**: The C code uses `malloc`/`free`. Rust has no direct equivalent needed here because we are translating the *logic*, not the memory management of a UAF bug. We compute the value directly in registers/stack.
*   **Ownership**: `value` is an `i32` (Copy type). `mode` is a `u8` (Copy type). No ownership transfer issues.
*   **Safety Types**: Use `i32` for arithmetic to match C `int`. The contract forces bounds `-99..=99` which guarantee no overflow for `2*x+3`.
*   **Bounds/Conversions**: 
    *   Input parsing uses `i64` to safely capture the string value before range checking against `i32::MIN/MAX` equivalents.
    *   The contract restricts input so `value` is always in `-99..=99`.
*   **Missing/Invalid State**: Represented by `None` return value from `uaf_consumed_message`.

## Boundary cases and verification

*   **Valid Mode 0**:
    *   Input: `10 0` -> `2*10+3 = 23`. Output: `23\n`.
    *   Input: `-50 0` -> `2*-50+3 = -97`. Output: `-97\n`.
*   **Valid Mode 1 (Repaired)**:
    *   Input: `10 1` -> `23`. Output: `23\n`.
    *   Input: `-99 1` -> `-195`. Output: `-195\n`.
*   **Invalid Value**:
    *   `100 0` -> `"invalid\n"`.
    *   `-100 0` -> `"invalid\n"`.
    *   `+99 0` -> `201`. (Leading `+` allowed by parser logic described in C `parse_arg`).
*   **Invalid Mode**:
    *   `10 2` -> `"invalid\n"`.
    *   `10 -1` -> `"invalid\n"`.
*   **Parse Errors**:
    *   `abc 0` -> `"invalid\n"`.
    *   `10 abc` -> `"invalid\n"`.
    *   `1.5 0` -> `"invalid\n"` (dot not allowed).
    *   `10 1 extra` -> `"invalid\n"` (argc != 3).
*   **Empty Input**:
    *   No args -> `"invalid\n"`.
*   **Verification Properties**:
    *   Check that `uaf_consumed_message(-99, 0) == Some(-195)`.
    *   Check that `uaf_consumed_message(99, 0) == Some(201)`.
    *   Check that `uaf_consumed_message(10, 2) == None`.
    *   Check that `uaf_consumed_message(100, 0) == None`.
    *   Ensure no panics or UB in the Rust code (the UAF is avoided by not allocating/freeing).
