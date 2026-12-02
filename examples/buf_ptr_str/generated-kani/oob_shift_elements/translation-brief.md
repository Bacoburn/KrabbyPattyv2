## Rust interface

**Public API**:
*   `pub fn oob_shift_elements(value: i32, mode: u8) -> Option<i32>`

**Call Graph**:
1.  `main` (crate root entry point)
    *   Parses `argv[1]` into `i32`.
    *   Parses `argv[2]` into `u8` (conceptually `0..=1`).
    *   Calls `oob_shift_elements(value, mode)`.
    *   Handles output based on `Option<i32>` return.

**Responsibility Split**:
*   **Parsing**: Inside `main`, using `str::parse` and validation logic mirroring C's `parse_arg`.
*   **Computation/Safety Check**: Inside `oob_shift_elements`. This is where the "repaired" logic for Mode 1 resides.
*   **Synchronization**: None required (single-threaded).
*   **Output**: Inside `main` via `println!` or `eprintln!` (contract specifies stdout for both success and error).

## Observable behavior

**Input Consumption**:
*   Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   **Format**: Base-10 integer, optional leading `+` or `-`, no whitespace.
*   **Limits**:
    *   `value`: Must be in `[-99, 99]`.
    *   `mode`: Must be `0` or `1`.
*   **EOF/Trailing Data**: `strtol` in C ensures `*end == '\0'`. In Rust, `str::parse::<i32>()` succeeds only if the entire string is parsed. Any trailing non-digit characters cause parse failure.

**Output & Exit Status**:
*   **Success (Valid Args + Mode 0)**: Prints `<result>\n` to stdout. `result = value + 2`. Exit status `0`.
*   **Invalid Args (Parse Failure or Out of Range)**: Prints `invalid\n` to stdout. Exit status `0`.
*   **Mode 1 (Repaired Undefined Behavior)**: Prints `None` logic (specifically `None` representation? No, contract says "Print the returned integer... Print `invalid`... for `None`").
    *   Wait, re-reading contract: "Print the returned integer and a newline. Print `invalid` and a newline for invalid arguments or `None`."
    *   Therefore, if `oob_shift_elements` returns `None`, `main` prints `invalid\n` to stdout. Exit status `0`.
*   **Stderr**: Always empty.

**Branching Logic Summary**:
1.  If arg count != 3 OR value parse fails OR mode parse fails OR value out of [-99, 99] OR mode not in {0, 1} -> Print `invalid`, exit 0.
2.  If mode == 0 -> Compute `value + 2`. Print result.
3.  If mode == 1 -> Return `None` (repairing UB). Print `invalid`.

## Step-by-step implementation

1.  **Implement `oob_shift_elements`**:
    *   **Input**: `value: i32`, `mode: u8`.
    *   **Preconditions/Checks**:
        *   Check if `mode != 0 && mode != 1`. If so, return `None`. (Note: The contract says "reject values outside -99..=99 and modes other than 0 or 1 with None **before computing**". This implies the helper itself must handle range checks for validity *semantics*, but specifically Mode 1 is a structural rejection).
        *   Actually, looking at the C code: `compute` does *not* check ranges. `main` checks ranges. The contract says: "Inside the helper, reject values outside `-99..=99` and modes other than 0 or 1 with `None`". This expands the helper's responsibility beyond the C code.
    *   **Logic**:
        *   If `value < -99` or `value > 99`: return `None`.
        *   If `mode != 0` (and we already filtered for 0/1, so this is effectively mode 1): return `None`.
        *   If `mode == 0`:
            *   Perform computation: `let result = value.checked_add(2)?;` (Though `value` is `-99..=99`, so overflow is impossible for `+2` on `i32`, but `checked_add` is safer).
            *   Return `Some(result)`.

    *   *Self-Correction*: The contract says "Check both ranges against the length before `.copy_within(0..length, 1)`." This implies a more complex simulation might be expected? No, it says "Scale the detail...". The C code uses `memmove` on an array of size 4.
    *   Let's look closer at the C logic for Mode 1 repair.
        *   C: `int cells[4] = {value, value + 1, value + 2, 0};`
        *   C: `size_t length = mode == 0 ? 3 : 4;`
        *   C: `memmove(cells + 1, cells, length * sizeof(int));`
        *   If Mode 1 (`length=4`): It moves 4 ints (16 bytes) starting at `cells` to `cells+1`. This overwrites `cells[3]` and reads past the end if not careful? No, `memmove` handles overlap. It copies `cells[0..4]` to `cells[1..5]`. `cells[3]` gets overwritten by `cells[2]`. Wait.
            *   Source: `cells + 0`. Dest: `cells + 1`. Length: 4 ints.
            *   `cells[1] = cells[0]`
            *   `cells[2] = cells[1]` (original)
            *   `cells[3] = cells[2]` (original)
            *   Read past buffer? `memmove` reads 4 ints from source. Source is `cells`. Valid indices 0,1,2,3. It reads all valid memory. It writes to dest `cells+1`. Valid indices for dest are 1,2,3. Writing the 4th int (from source index 3) to dest index 4 (`cells[4]`) is **Out of Bounds**. This is the UB.
    *   **Rust Repair**: The contract says "use that result" for the repaired path? No, it says "If the contract defines a repaired result... use that result." It doesn't explicitly define a numerical result for Mode 1. It says "Mode 1 returns `None`". So the repair is simply rejecting it.

2.  **Implement `main`**:
    *   Import `std::env`.
    *   Get args: `let args: Vec<String> = std::env::args().collect();`
    *   Check `args.len() == 3`. If not, print `invalid\n`, exit 0.
    *   Parse `value`:
        *   Use `args[1].parse::<i32>()`.
        *   Manual validation or helper: The contract says "Both are base-10 integers...". `str::parse` handles signs and digits.
        *   Check range `-99..=99`. If outside, return `None` effectively (handled in next step).
    *   Parse `mode`:
        *   Use `args[2].parse::<u8>()`.
        *   Check if `mode != 0 && mode != 1`.
    *   Combine: Call `oob_shift_elements(value, mode)`.
    *   Output:
        *   If `Some(n)`: `println!("{}", n);`
        *   If `None`: `println!("invalid");`

## Rust ownership and safety decisions

*   **C Pointers/Arrays**: `cells` is a stack-allocated array of 4 ints. C accesses it with `memmove`. The UB comes from writing out-of-bounds in Mode 1.
*   **Rust Equivalents**:
    *   We do not need to allocate the array or perform the move because the contract explicitly mandates rejecting Mode 1 with `None`.
    *   Therefore, we avoid any potential panic or OOB access by checking `mode == 0` first.
*   **Ownership**:
    *   Command line arguments (`String`) are owned by the `Vec` returned from `args()`. They are passed as `&str` to `parse`.
    *   No complex borrowing chains.
*   **Type Safety**:
    *   `value: i32`. Range check `-99..=99` prevents any edge case issues, though arithmetic `value + 2` fits in `i32` easily.
    *   `mode: u8`. Checked against `0` and `1`.

## Boundary cases and verification

*   **Input**: `0 0` -> `oob_shift_elements(0, 0)` -> `Some(2)` -> Print `2`.
*   **Input**: `99 0` -> `oob_shift_elements(99, 0)` -> `Some(101)` -> Print `101`.
*   **Input**: `-99 0` -> `oob_shift_elements(-99, 0)` -> `Some(-97)` -> Print `-97`.
*   **Input**: `100 0` -> Helper rejects value range -> `None` -> Print `invalid`.
*   **Input**: `-100 0` -> Helper rejects value range -> `None` -> Print `invalid`.
*   **Input**: `50 1` -> Helper rejects mode (or computes UB in C, but we repair) -> `None` -> Print `invalid`.
*   **Input**: `50 2` -> Helper rejects mode -> `None` -> Print `invalid`.
*   **Input**: `abc 0` -> Parse fails -> Print `invalid`.
*   **Input**: `50 abc` -> Parse fails -> Print `invalid`.
*   **Input**: `+50 +0` -> `str::parse` handles `+` sign. Value 50, Mode 0. -> `Some(52)`.
*   **Input**: `-50 -1` -> Mode parse fails (unsigned) or value negative? Wait, mode arg is `-1`. `u8::parse` will fail for `-1`. -> `invalid`.
*   **Invariant**: The helper must strictly enforce `-99..=99` and `mode in {0,1}` to satisfy the contract's requirement that the verifier can call it with full domain values safely.

### Implementation Code Structure

```rust
pub fn oob_shift_elements(value: i32, mode: u8) -> Option<i32> {
    // Contract: Reject values outside -99..=99 and modes other than 0 or 1
    if value < -99 || value > 99 {
        return None;
    }
    
    if mode != 0 && mode != 1 {
        return None;
    }

    // Mode 1 is the repair path for undefined behavior (out of bounds memmove)
    if mode == 1 {
        return None;
    }

    // Mode 0: returns value + 2
    // Checked add is safe here as -99 + 2 fits in i32, but good practice.
    value.checked_add(2).map(|res| res)
}
```

Note on the contract phrase "Check both ranges against the length before `.copy_within...`": This suggests a mental model of *why* we reject it, but since we return `None`, we don't actually perform the copy. The instruction is to prevent the unsafe operation by validating inputs first.
