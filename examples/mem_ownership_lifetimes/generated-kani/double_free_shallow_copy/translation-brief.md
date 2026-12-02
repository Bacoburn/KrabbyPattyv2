## Rust interface

The contract exposes a single public entry point at the crate root. The `main` function is responsible for CLI parsing and invoking this helper.

**Public Helper Signature:**
```rust
pub fn double_free_shallow_copy(value: i32, mode: u8) -> Option<i32>
```

**Caller Responsibilities (`main`):**
1.  Parse `argv[1]` as an `i32` in range `-99..=99`.
2.  Parse `argv[2]` as a `u8` in range `0..=1`.
3.  Call `double_free_shallow_copy(value, mode)`.
4.  If `Some(v)`, print `v` followed by `\n`.
5.  If `None`, print `"invalid"` followed by `\n`.
6.  Exit with status `0` in all cases (success or invalid input).

**Module Responsibilities:**
*   **Parsing:** Handled entirely in `main` using `std::str::FromStr` or manual checks to match C's `parse_arg` strictness.
*   **Computation:** Handled in `double_free_shallow_copy`. The function must ensure memory safety without explicit raw pointer manipulation, adhering to the "repaired" semantics for Mode 1.
*   **Output:** Handled in `main` via `println!`.

## Observable behavior

**Input Consumption:**
*   Expects exactly 3 arguments (`argc == 3`). If not, print `"invalid\n"` and exit 0.
*   `VALUE` (`argv[1]`): Base-10 integer, optional `+` or `-` prefix, no whitespace. Must be in `-99..=99`.
*   `MODE` (`argv[2]`): Base-10 integer, optional `+` or `-` prefix, no whitespace. Must be in `0..=1`.
*   **Validation Logic:** Matches C's `parse_arg`:
    *   First char must be digit, `+`, or `-`.
    *   `strtol` equivalent must consume entire string (no trailing chars).
    *   Result must fit within bounds.

**Output Specifications:**
*   **Success Path (Modes 0 and 1):** Prints `value - 8` followed by a newline. Exit status `0`.
*   **Invalid Input Path:** Prints `"invalid"` followed by a newline. Exit status `0`.
*   **Stderr:** Empty in all paths.

**Semantics of Modes:**
*   **Mode 0:** Safe path. Computes `value - 8`. Returns `Some(result)`.
*   **Mode 1:** C code has Undefined Behavior (double free). Contract requires a "repaired" result. The computed value `value - 8` is still valid and returned. Returns `Some(result)`.

## Step-by-step implementation

1.  **Implement `main`:**
    *   Check `std::env::args().len() == 3`. If false, print `"invalid\n"` and return.
    *   Extract `argv[1]` and `argv[2]`.
    *   **Parse VALUE:**
        *   Call `i32::from_str(argv[1])`.
        *   Check if the result is `Ok(val)` AND `-99 <= val <= 99`.
        *   If fail, print `"invalid\n"` and return.
    *   **Parse MODE:**
        *   Call `u8::from_str(argv[2])` (or parse as i32 then cast/check). Note: C allows negative strings for mode if they convert to 0/1? No, C `strtol` with min 0 max 1 handles it. Rust `u8::from_str` is stricter on sign but matches the range constraint effectively if we validate range after parsing as i32 or handle signs explicitly.
        *   *Safer approach matching C:* Parse as `i32` first, check range `0..=1`, then cast to `u8`. This handles `+1`, `-0` (invalid for u8? No, -0 is 0), etc., consistently with `strtol`.
        *   Check if the result is `Ok(mode_val)` AND `0 <= mode_val <= 1`.
        *   If fail, print `"invalid\n"` and return.
    *   **Compute:** Call `double_free_shallow_copy(value, mode as u8)`.
    *   **Print:**
        *   If `Some(res)`, `println!("{}", res)`.
        *   Else, `println!("invalid")`.

2.  **Implement `double_free_shallow_copy`:**
    *   **Validation:** Check `value` is in `-99..=99` and `mode` is `0` or `1`. If not, return `None`.
    *   **Computation Logic:**
        *   Calculate `raw_result = value - 8`.
        *   **Mode 0 (Defined):**
            *   In C: Allocates buffer, writes value, shallow copies struct, reads back, frees second, frees first.
            *   Rust Equivalent: No actual allocation needed for the result. We simply need to demonstrate ownership safety.
            *   Implementation: Create a `struct Owner { data: i32 }`. Initialize it with `value - 8`. Deep clone it to simulate the "independent ownership" repair requirement, or simply use a reference if no state change occurs.
            *   *Constraint Check:* "Produce the stored result with exactly one owner of each allocation." Since we don't have dynamic allocation in safe Rust for this simple scalar, we represent the "owner" concept via a `Box<i32>` or just local variables that strictly adhere to ownership rules.
            *   To satisfy the prompt's request for "deep clone" or "borrow": Use a `Box` to simulate the allocated buffer. Clone the `Box` (which allocates a new buffer) to ensure independent ownership, then drop them safely.
        *   **Mode 1 (Repaired):**
            *   C has UB here due to double free.
            *   Rust Implementation: Must NOT double free. Using `Box<i32>` ensures single owner semantics. We create one owner, derive the result, and drop it exactly once.
    *   **Return:** `Some(raw_result)`.

**Pseudocode for Mode Handling:**
```rust
pub fn double_free_shallow_copy(value: i32, mode: u8) -> Option<i32> {
    // 1. Validate Inputs
    if !(-99..=99).contains(&value) || (mode != 0 && mode != 1) {
        return None;
    }

    let result = value - 8;

    match mode {
        0 => {
            // Defined path: Simulate struct copy with independent ownership.
            let owner_a = Box::new(result);
            
            // Shallow copy simulation: We need *independent* ownership per contract repair instructions?
            // Contract says: "Use ... a deep clone for independent ownership."
            let mut owner_b = Box::new(*owner_a); // Deep clone of the value
            
            // Read result from one of them (order doesn't matter for scalar, but must be before drop)
            let retrieved = *owner_a;
            
            // Drop both safely (no double free)
            drop(owner_a);
            drop(owner_b);
            
            Some(retrieved)
        },
        1 => {
            // Repaired path: Avoid double free.
            // Use exactly one owner.
            let mut owner = Box::new(result);
            let retrieved = *owner;
            drop(owner); // Single free
            Some(retrieved)
        }
    }
}
```

## Rust ownership and safety decisions

1.  **Ownership of Resources:**
    *   C uses `malloc`/`free` with manual struct field management.
    *   Rust uses `Box<i32>` to simulate the allocated buffer `data`. `Box` provides unique ownership. When a `Box` is dropped, memory is freed automatically.
    *   **Shallow vs Deep Copy:** The contract explicitly asks to "Use ... a deep clone for independent ownership" in the repaired path context or general instruction. In safe Rust, copying a `Box` (via `Box::new(*box_val)`) creates a new allocation, ensuring that `owner_a` and `owner_b` own distinct memory blocks, thus preventing double-free bugs inherent in C's shallow copy.

2.  **Memory Safety:**
    *   There are no raw pointers (`*mut i32`). All access goes through safe references or owned boxes.
    *   The "double free" is impossible because `Box` implements `Drop` exactly once per instance, and we never attempt to free the same memory location twice by design.

3.  **Type Conversions:**
    *   `value: i32`: Direct arithmetic. No overflow checks are needed for `-99 - 8` which fits in `i32`.
    *   `mode: u8`: Used only for branching. Validated to be 0 or 1.

4.  **Trait Imports:**
    *   `std::boxed::Box`
    *   `std::str::FromStr` (for parsing in main)
    *   `std::env::args`

## Boundary cases and verification

**Inputs to Test:**

1.  **Valid Mode 0:** `10 0`
    *   Expected Output: `2\n` (`10 - 8`)
    *   Exercises: Valid computation, safe struct simulation (if used), single/double drop logic.
2.  **Valid Mode 1:** `10 1`
    *   Expected Output: `2\n` (`10 - 8`)
    *   Exercises: Repaired behavior for undefined C path. Ensures no UB in Rust.
3.  **Boundary Value (Min):** `-99 0`
    *   Expected Output: `-107\n`
    *   Exercises: Lower bound check, arithmetic underflow protection (none needed for i32).
4.  **Boundary Value (Max):** `99 1`
    *   Expected Output: `91\n`
    *   Exercises: Upper bound check.
5.  **Invalid Value (Out of Range):** `100 0`
    *   Expected Output: `invalid\n`
    *   Exercises: Validation rejection.
6.  **Invalid Mode (Out of Range):** `10 2`
    *   Expected Output: `invalid\n`
    *   Exercises: Validation rejection.
7.  **Invalid Argument Count:** `10`
    *   Expected Output: `invalid\n`
    *   Exercises: `argc != 3` check.
8.  **Non-numeric Input:** `abc 0`
    *   Expected Output: `invalid\n`
    *   Exercises: Parsing failure.
9.  **Trailing Whitespace in Arg:** `10 0 ` (if arg[2] is `"0 "`)
    *   C `parse_arg` checks `*end != '\0'`. Rust `FromStr` ignores trailing whitespace? No, `from_str` does not ignore trailing whitespace. `"0 "`.parse::<u8>() fails. Matches C behavior if we assume strict string matching. If the CLI passes args with spaces stripped by shell, this is moot. But strictly, `argv[2]` is the string.
10. **Empty String:** `` 0
    *   Expected Output: `invalid\n`
    *   Exercises: Parsing failure on empty input.

**Verification Properties:**
*   The helper must return `None` for invalid inputs.
*   The helper must return `Some(value - 8)` for valid inputs in both modes.
*   No panics should occur during valid or invalid execution paths within the helper's contract bounds.
*   The CLI must exit 0 on all paths.
