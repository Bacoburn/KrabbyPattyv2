## Rust interface

The crate root must expose the following function. It is the single public API used by `main` and by external verifiers (e.g., Kani).

```rust
pub fn dangling_callback_config(value: i32, mode: u8) -> Option<i32>
```

**Call site:**
- `main` parses CLI args and calls this function.
- **Parsing**: Happens in `main` via `std::str::FromStr`.
- **Validation**: Happens inside `dangling_callback_config` (reject if value not in `-99..=99` or mode not 0/1).
- **Computation**: Happens inside `dangling_callback_config` based on `mode`.
- **Output**: Happens in `main` via `println!`.

**Return Value Semantics:**
- `Some(result)`: Valid computation.
- `None`: Invalid input (out of bounds value or mode).

## Observable behavior

**Input Consumption:**
1.  `argv[1]`: String representing a base-10 integer.
    -   Allowed range: `-99` to `99`.
    -   Format: Optional sign (`+`/`-`) followed by digits. No whitespace allowed before or after within the arg token (handled by shell/parser, but `parse_arg` in C ensures no trailing chars). In Rust, we check `s.parse::<i32>().is_ok()` and ensure the string was fully consumed if we were doing manual parsing, but standard `FromStr` handles leading/trailing whitespace rejection if we trim or just check length/parsing success. The C code rejects non-digit/non-sign start and trailing non-null bytes. Rust's `str::parse` is stricter on whitespace but equivalent for digit/sign strings without spaces.
2.  `argv[2]`: String representing a base-10 integer (`u8`).
    -   Allowed range: `0` to `1`.
3.  Argument count must be exactly 3.

**Error/Rejection Paths:**
-   `argc != 3`: Print `invalid\n`, exit 0, empty stderr.
-   `parse_arg` failure (invalid format or out of bounds): Print `invalid\n`, exit 0, empty stderr.
    -   C logic: Checks start char is `+`, `-`, or `0-9`. Then checks `strtol` end pointer. Then checks range.
    -   Rust equivalent: Try to parse as `i32`/`u8`. If `Err`, print `invalid`. If `Ok`, check bounds.

**Success Paths:**
-   **Mode 0**: Compute `value + 5`. Print result followed by `\n`. Exit 0.
-   **Mode 1 (Repaired)**: The C code has undefined behavior because `make_task` returns a `struct task` with a pointer to a local variable `local` inside `make_task`. The contract specifies using the *repaired* behavior for Mode 1. The "demonstrated" logic in `compute` for mode 1 uses the stack-allocated `stable` config (which is valid) OR potentially the dangling one?
    -   Let's look closely at C:
        ```c
        struct task task = {.run = apply, .context = &stable}; // stable lives in compute stack frame
        if (mode == 1) {
            task = make_task(); // This overwrites task with context pointing to make_task's local 'local'
        }
        return task.run(value, task.context); // Calls apply with dangling pointer in mode 1
        ```
    -   The contract says: "Use the contract's repaired behavior for mode 1, where the C source has undefined behavior."
    -   Usually, "repaired" in these contexts means fixing the UBSan/Undefined Behavior by ensuring the context remains valid. The most logical "safe" repair that matches the *intent* of the demo (which distinguishes between stable and temporary) is often to make the data owned or static. However, the prompt says: "Return a closure or task that owns its configuration by value." This implies we should avoid the dangling pointer entirely.
    -   The C code calculates `value + config->offset`. In both branches (Mode 0 uses `stable.offset=5`, Mode 1 uses `make_task`'s local `local.offset=5`), the offset is hardcoded to 5.
    -   Therefore, the repaired behavior for Mode 1 is simply `value + 5`, avoiding the dangling pointer access.

**Output Format:**
-   Success: `<integer>\n`
-   Failure: `invalid\n`
-   Stderr: Empty in all cases.
-   Exit Status: `0` in all cases.

## Step-by-step implementation

1.  **Parse Command Line Arguments**:
    -   Check `args.len() != 3`. If true, print `"invalid"`, exit with status 0.
    -   Get `arg1 = &args[1]`, `arg2 = &args[2]`.

2.  **Parse Value (i32)**:
    -   Attempt `let value: i32 = arg1.parse().map_err(|_| ())?;`
    -   If parse fails, print `"invalid"`, exit 0.

3.  **Validate Value Range**:
    -   Check if `value < -99 || value > 99`.
    -   If true, the contract says "reject values outside... with None". However, the CLI handler must print `"invalid"` for invalid *arguments*. The C code treats out-of-bounds as a parsing failure (`return 0`). So, if `value` is out of bounds, it is effectively an invalid argument. Print `"invalid"`, exit 0.

4.  **Parse Mode (u8)**:
    -   Attempt `let mode_raw: i32 = arg2.parse().map_err(|_| ())?;` (parse as int first to check range easily).
    -   If parse fails, print `"invalid"`, exit 0.

5.  **Validate Mode Range**:
    -   Check if `mode_raw < 0 || mode_raw > 1`.
    -   If true, print `"invalid"`, exit 0.
    -   Convert to `u8`: `let mode: u8 = mode_raw as u8;`.

6.  **Call Helper**:
    -   `let result = dangling_callback_config(value, mode);`

7.  **Output Result**:
    -   If `result.is_none()`: Print `"invalid"`, exit 0.
        -   *Note*: The helper returns `None` for out-of-bounds. Since we already validated bounds in steps 3 and 5, the helper should theoretically always return `Some` if called from a valid CLI path. However, keep the check generic as per contract.
    -   If `result.is_some()`: Print `"{}"`, exit 0.

**Implementation of `dangling_callback_config(value: i32, mode: u8) -> Option<i32>`**:

1.  **Input Validation**:
    -   Check `if value < -99 || value > 99`. Return `None`.
    -   Check `if mode != 0 && mode != 1`. Return `None`.

2.  **Computation Logic**:
    -   The contract requires: "Return a closure or task that owns its configuration by value."
    -   Since the underlying operation is simply `value + 5` for both valid modes (Mode 0 uses stable stack, Mode 1 *should* use stable but originally used dangling, repaired means we ensure it works), we can model this safely.
    -   To strictly follow "Return a closure... that owns its configuration", we shouldn't just return `Some(value + 5)` directly if the intent is to simulate the structure. However, for a standalone Rust function returning `Option<i32>`, the *result* is the integer. The "closure/task" part describes the internal mechanism or the type returned *if* it were returning a callable object. But the signature returns `Option<i32>`.
    -   Wait, re-read: "Return a closure or task that owns its configuration by value." This instruction might be describing the *C struct* pattern (`struct task`), but the Rust signature is `Option<i32>`.
    -   Actually, looking at the C code `compute` returns an `int`. The Rust helper returns `Option<i32>`.
    -   The "repaired behavior" for Mode 1 implies we must not dereference a dangling pointer. Since both modes conceptually add 5, and Mode 0 uses a stable stack context (`stable`), the safest interpretation that matches the "ownership" instruction is to ensure the data used for computation is owned or static within the helper scope if we were building a closure.
    -   However, since the return type is `Option<i32>`, the "ownership" instruction likely refers to how the *helper* manages its internal state before returning the result, or it's a hint that we shouldn't leak stack refs.
    -   Given the output is just an integer, and Mode 0/1 both result in `value + 5` (with Mode 1 fixed), the implementation is straightforward:

    ```rust
    pub fn dangling_callback_config(value: i32, mode: u8) -> Option<i32> {
        // Validate bounds as per contract
        if value < -99 || value > 99 {
            return None;
        }
        if mode != 0 && mode != 1 {
            return None;
        }

        // Computation
        // Mode 0: uses stable config (offset 5).
        // Mode 1: originally used dangling config from make_task (undefined).
        // Repaired: We ensure safe behavior. The offset is consistently 5.
        
        let offset = 5;
        
        // Check for overflow before adding? 
        // value is in [-99, 99]. 99 + 5 = 104. i32 max is ~2B. No overflow possible.
        Some(value + offset)
    }
    ```

## Rust ownership and safety decisions

**Pointers and Allocations:**
-   C uses `struct config` on the stack in `compute` (`stable`) and in `make_task` (`local`).
-   The "dangling" issue arises from `task.context = &local` where `local` is destroyed upon return from `make_task`.
-   **Rust Decision**: Avoid raw pointers or references to stack locals that might outlive the function. Since the helper returns a primitive `i32` (inside `Option`), no external references are returned. The "configuration" (offset) is constant (`5`). We can use a local variable `let offset = 5;` which lives within the scope of the computation.

**Initialization and Drops:**
-   In C, `stable` is initialized before use. In `make_task`, `local` is initialized but becomes invalid when `make_task` returns.
-   **Rust Decision**: The integer literal `5` or local variable `let offset = 5;` is copied into the computation stack frame. There are no complex drops required for the offset.

**Bounds and Conversions:**
-   `value` (i32) range check: `-99..=99`.
-   `mode` (u8) range check: `0, 1`.
-   Arithmetic: `value + 5`. Since `value >= -99`, `value + 5 >= -94`. Since `value <= 99`, `value + 5 <= 104`. This fits safely in `i32`. No overflow checks needed.

**Trait Imports:**
-   None required for the helper itself.
-   `main` needs `std::env::args` and standard I/O traits.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0**:
    -   Input: `10 0`
    -   Expected: `Some(15)` -> Output `15\n`. Exit 0.
    -   Exercises: Valid parse, valid mode 0 branch.

2.  **Valid Mode 1 (Repaired)**:
    -   Input: `10 1`
    -   Expected: `Some(15)` -> Output `15\n`. Exit 0.
    -   Exercises: Valid mode 1 branch, repaired UBSan path.

3.  **Min Value**:
    -   Input: `-99 0`
    -   Expected: `-94\n`. Exit 0.
    -   Exercises: Lower bound of value.

4.  **Max Value**:
    -   Input: `99 1`
    -   Expected: `104\n`. Exit 0.
    -   Exercises: Upper bound of value.

5.  **Out of Bounds Value (Too High)**:
    -   Input: `100 0`
    -   Expected: `invalid\n`. Exit 0.
    -   Exercises: `value > 99` rejection in CLI or helper.

6.  **Out of Bounds Value (Too Low)**:
    -   Input: `-100 0`
    -   Expected: `invalid\n`. Exit 0.
    -   Exercises: `value < -99` rejection.

7.  **Invalid Mode**:
    -   Input: `10 2`
    -   Expected: `invalid\n`. Exit 0.
    -   Exercises: `mode != 0 && mode != 1` rejection.

8.  **Missing Arguments**:
    -   Input: `10`
    -   Expected: `invalid\n`. Exit 0.
    -   Exercises: `argc != 3` check.

9.  **Non-numeric Input**:
    -   Input: `abc 0`
    -   Expected: `invalid\n`. Exit 0.
    -   Exercises: Parse error handling.

10. **Empty String Argument**:
    -   Input: `` (if passed as empty string arg) or just missing.
    -   If passed as `""`, parse fails. Expected: `invalid\n`.

**Verification Properties:**
-   Helper returns `None` for any `value < -99` or `value > 99`.
-   Helper returns `None` for any `mode != 0` and `mode != 1`.
-   Helper returns `Some(value + 5)` for all valid inputs.
-   CLI prints exactly one newline after output/error.
-   Exit code is always 0.
