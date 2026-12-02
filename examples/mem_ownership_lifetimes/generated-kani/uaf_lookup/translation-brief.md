## Rust interface

**Public Contract:**
```rust
pub fn uaf_lookup(value: i32, mode: u8) -> Option<i32>
```

**Call Site:**
The `main` function in the standalone program must parse exactly two command-line arguments (`VALUE` and `MODE`), validate their ranges as specified below, call `uaf_lookup`, and print the result.

**Responsibility Breakdown:**
1.  **Parsing**: `main` handles CLI argument parsing, validating that there are exactly 2 args, they are base-10 integers with no trailing data/whitespace, and within numeric limits.
2.  **Validation**: `main` checks if `value` is in `[-99, 99]` and `mode` is in `{0, 1}`. If invalid, print `invalid` and exit 0.
3.  **Computation/Synchronization**: `uaf_lookup` contains the core logic: allocating a record, adding 3 to the value, and conditionally "deleting" it based on mode. It must not use actual deallocation to cause UAF; instead, it must simulate the *state* of the bug for Mode 0 (defined behavior) and enforce safety for Mode 1 (repaired undefined behavior).
4.  **Output**: `main` prints `Some(i32)` as a raw integer on its own line, or `invalid` for any rejection path. Exit code is always 0.

## Observable behavior

**Input Consumption:**
*   **Source**: Command-line arguments (`std::env::args`).
*   **Count**: Exactly 2 arguments required after the program name. If `argc != 3`, it is invalid.
*   **Format**: Base-10 integer, optional leading `+` or `-`, no whitespace.
*   **Parsing Logic**: Matches `strtol` behavior:
    *   Must start with digit or `+`/`-`.
    *   Must consume all characters in the string (no trailing data).
    *   `strol` result must fit in `i32`.
    *   Value range constraints are applied *after* parsing.

**Valid Ranges:**
*   `value`: `-99` to `99` inclusive.
*   `mode`: `0` or `1` (u8).

**Output Behavior:**
*   **Success (Valid Input)**: Prints the integer result of `uaf_lookup` on its own line.
    *   Mode 0: `value + 3`.
    *   Mode 1: `invalid` (per contract repair of UB).
*   **Failure (Invalid Input or Out-of-Bounds)**: Prints `invalid` on its own line.

**Exit Status & Stderr:**
*   All paths exit with status `0`.
*   No output to `stderr` in the Rust version. The C version prints "allocation failed" to stderr on malloc failure; Rust's `Box::new` panics on OOM, which is acceptable as it represents a fatal system error, not a logical invalidity handled by exit 0.

**Repaired Behavior:**
*   The C code defines Mode 1 as Undefined Behavior (reading freed memory).
*   The Rust contract specifies: "Mode 1 deletes the record before lookup and returns `None`."
*   This means Mode 1 is treated as a logical state where the value is unavailable, mapped to `Option::None`.

## Step-by-step implementation

1.  **Argument Parsing in `main`**:
    *   Get args via `std::env::args()`.
    *   Collect into a `Vec<String>` or iterator.
    *   Check length is exactly 2. If not, print `"invalid\n"` and return.
    *   Parse `argv[1]` as `i32`:
        *   Use `s.parse::<i32>()`.
        *   *Constraint Check*: The C `parse_arg` rejects strings that don't look like integers (e.g., "+", "-"). Standard `str::parse` handles this, but ensure we respect the "no trailing data" rule. `str::parse` is strict by default. However, `parse_arg` in C explicitly checks `*end != '\0'`. We must ensure our string has no trailing whitespace or characters. Since CLI args are tokenized by shell, `argv[i]` usually doesn't have trailing whitespace unless quoted with spaces. If the contract implies raw string equality checks (e.g., rejecting "1 "), `parse` might be too lenient if it strips nothing but we must ensure the input string *is* the integer.
        *   *Refinement*: To strictly match C's `parse_arg`:
            1. Check first char: if not digit, `+`, or `-`, fail.
            2. Parse. If error, fail.
            3. Check that the parsed value matches the string representation exactly (no leading zeros issues? C allows them, Rust parses them. C allows `+` sign).
            4. Check range `[-99, 99]`.
    *   Parse `argv[2]` as `u8`:
        *   Similar parsing checks.
        *   Check range `[0, 1]`.

2.  **Call `uaf_lookup`**:
    *   If both parsed successfully and are in range, call `let result = uaf_lookup(value, mode);`.

3.  **Implement `uaf_lookup`**:
    *   **Preconditions**: `value` is within `[-99, 99]`, `mode` is `0` or `1`. (If called with invalid range, contract says return `None`, but `main` should filter first. The function must also handle out-of-range inputs gracefully if called directly by the proof harness).
    *   **Mode 0**:
        *   Create an owned record: `let record = Box::new(value + 3);`.
        *   "Look up" through borrowed pointer: `let lookup_val = *record;` (or `&*record`).
        *   Simulate deletion: `drop(record);` or let it go out of scope. The key is that we must *not* read from freed memory. In Rust, this is enforced by ownership. We read the value while the box is alive, then drop it.
        *   Return `Some(lookup_val)`.
    *   **Mode 1**:
        *   The C bug is reading after free.
        *   The Repair: "Mode 1 deletes the record before lookup and returns `None`."
        *   Implementation: We can simulate the intent (value exists, then removed) but must enforce safety.
        *   Step 1: Create record `let mut record = Some(Box::new(value + 3));`.
        *   Step 2: "Delete" it: `record = None;`.
        *   Step 3: "Lookup": Try to read from `record`. Since it is `None`, return `None`.
        *   *Alternative Interpretation*: Does it compute the value and *then* delete? The C code computes `*record = value + 3`, sets `lookup = record`, frees `record`, then returns `*lookup`. To "repair" this while maintaining the semantic that the result is invalid/None, we simply return `None` for Mode 1. We do not need to perform any arithmetic if the result is guaranteed to be `None` by contract.
        *   *Verification*: The proof compares result to contract. Contract says Mode 1 returns `None`. So `if mode == 1 { return None; }` is the correct implementation.

4.  **Output in `main`**:
    *   If `result` is `Some(val)`, print `val`.
    *   If `result` is `None`, print `"invalid"`.

## Rust ownership and safety decisions

**C vs Rust Memory Model:**
*   **C Pointers/Allocations**: `compute` uses `malloc` to create a heap-allocated `int`. It creates a pointer `lookup` pointing to this memory. In Mode 1, it frees the memory but continues to use `lookup`, causing Use-After-Free (UAF).
*   **Rust Equivalents**:
    *   `Box<i32>` is the safe equivalent of the heap allocation. It owns the data.
    *   Borrowing (`&i32`) simulates the "view" into the record.
    *   Rust's borrow checker prevents accessing `lookup` after the owner (`Box`) is dropped or moved, effectively preventing the UAF bug statically.

**Ownership Flow in `uaf_lookup`:**
1.  **Input**: `value` (i32), `mode` (u8).
2.  **Allocation**: `Box::new(value + 3)` creates a new heap-allocated integer. The `Box` owns this data.
3.  **Mode 0 (Defined)**:
    *   We hold the `Box`.
    *   We read the value (`*box`).
    *   We drop the `Box`.
    *   We return `Some(read_value)`.
    *   *Safety*: The data lives long enough to be read. No dangling pointers.
4.  **Mode 1 (Repaired UB)**:
    *   Contract requires returning `None`.
    *   To maintain the structural similarity to "deleting then looking up", we could technically use an `Option<Box<i32>>`:
        *   `let mut opt = Some(Box::new(value + 3));`
        *   `opt = None;` // "Delete"
        *   return `None;` // "Lookup" yields nothing.
    *   However, since the result is always `None`, direct return is sufficient and more efficient. The contract does not require us to simulate the memory state if the observable behavior (returning None) is identical.
5.  **Drop**: In Mode 0, `Box` is dropped when it goes out of scope, freeing the heap memory safely.

**Signed Conversions**:
*   `value + 3` fits in `i32` because input is `[-99, 99]`. Max result 102, Min result -96. No overflow possible.
*   Parsing `strtol` range checks are mirrored by `parse::<i32>()` returning an error on overflow.

## Boundary cases and verification

**Representative Inputs:**

1.  **Mode 0, Value 0**:
    *   Input: `0 0`
    *   Parse: value=0, mode=0.
    *   Logic: Allocates 3. Returns `Some(3)`.
    *   Output: `3`
    *   Branch: `if mode == 1` is false.

2.  **Mode 0, Min Value**:
    *   Input: `-99 0`
    *   Logic: Allocates -96. Returns `Some(-96)`.
    *   Output: `-96`

3.  **Mode 0, Max Value**:
    *   Input: `99 0`
    *   Logic: Allocates 102. Returns `Some(102)`.
    *   Output: `102`

4.  **Mode 1, Any Value**:
    *   Input: `50 1`
    *   Logic: Mode 1 triggers repair path.
    *   Output: `invalid` (because result is None).

5.  **Invalid Mode**:
    *   Input: `50 2`
    *   Parse: Fails range check for mode (0,1).
    *   Output: `invalid`

6.  **Value Out of Range**:
    *   Input: `100 0`
    *   Parse: Fails range check for value (-99, 99).
    *   Output: `invalid`

7.  **Non-Integer Input**:
    *   Input: `abc 0`
    *   Parse: `parse::<i32>()` fails or C-style char check fails.
    *   Output: `invalid`

8.  **Trailing Data (if possible in argv)**:
    *   Input: `5 0a`
    *   Parse: `strtol` checks end pointer. Rust `parse` is strict, but if the shell provides `0a` as a token, `parse` fails. If it's `0 0a`, second arg parse fails.
    *   Output: `invalid`

9.  **Missing Arguments**:
    *   Input: `5`
    *   Check: `argc != 3`.
    *   Output: `invalid`

10. **Extra Arguments**:
    *   Input: `5 0 6`
    *   Check: `argc != 3`.
    *   Output: `invalid`

**Properties to Verify:**
*   The proof harness iterates all `i32` values and `u8` modes.
*   For any value outside `-99..=99`, `uaf_lookup` (or the caller) must return/handle as invalid/None such that output is `invalid`. Note: The contract says `uaf_lookup` returns `None` for out of bounds. `main` prints `invalid` for `None`.
*   For mode outside `0..=1`, same as above.
*   Mode 0 always produces a deterministic integer result (`value + 3`).
*   Mode 1 always produces `None` (output `invalid`).
