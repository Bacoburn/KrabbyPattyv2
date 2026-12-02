## Rust interface

The crate root must export a single public helper and provide a `main` function.

**Public Helper:**
```rust
pub fn null_empty_list(value: i32, mode: u8) -> Option<i32>
```

**Callers:**
*   `main`: Calls `null_empty_list` after parsing CLI arguments. It is responsible for formatting output (`Some(i)` vs `"invalid"`).
*   Kani/Verifier: Calls `null_empty_list` directly with arbitrary `i32` and `u8` values to verify safety and correctness properties.

**Responsibility Split:**
*   **Parsing**: Handled in `main` (stdlib `str::parse` or manual digit checking).
*   **Validation**: Handled inside `null_empty_list` (bounds check on `value`, mode check on `mode`).
*   **Computation**: Handled inside `null_empty_list`.
*   **Output/Exit**: Handled in `main` (`println!`, `std::process::exit(0)`).

## Observable behavior

**Input Consumption:**
*   Reads `argv[1]` and `argv[2]`.
*   Expects exactly 3 arguments (`argc == 3`). If `argc != 3`, prints `invalid\n` and exits 0.
*   `VALUE`: Base-10 integer, optional leading `+` or `-`, no whitespace. Range: `-99..=99`.
*   `MODE`: Base-10 integer, no whitespace. Range: `0..=1`.
*   Invalid format (non-digit chars where expected), out-of-bounds values, or extra characters cause "invalid" output and exit 0.

**Computation Logic:**
*   If `mode == 0`: Returns `Some(value + 12)`. This corresponds to the defined C path where a temporary node is created, its address taken, and its value read.
*   If `mode != 0` (specifically `1` in CLI, but any non-zero in Kani): Returns `None`. This repairs the undefined behavior in C where `head` is `NULL` and `head->value` is dereferenced.

**Output:**
*   **Success/Valid Input**: Prints the integer result followed by `\n`. Exit status 0.
*   **Invalid Input/Mode 1**: Prints `invalid\n`. Exit status 0.
*   **stderr**: Always empty.

## Step-by-step implementation

1.  **Implement `null_empty_list(value: i32, mode: u8) -> Option<i32>`**:
    *   **Validation**:
        *   Check if `value < -99` or `value > 99`. If true, return `None`.
        *   Check if `mode != 0` and `mode != 1`. If true, return `None`. (Note: The contract says "modes other than 0 or 1", but the C code only defines mode 1 as UB. We strictly follow the Rust contract to reject non-0/1 modes).
    *   **Branching**:
        *   If `mode == 0`:
            *   Compute `result = value + 12`.
            *   Return `Some(result)`.
        *   Else (`mode != 0`):
            *   Return `None`. This prevents the null dereference.
    *   **Note**: Do not use any pointers or unsafe code here. The "head" concept is abstracted into the boolean check of `mode == 0`.

2.  **Implement `main()` in `src/main.rs`**:
    *   Check `std::env::args().count()`. If not 3, print `invalid` and exit 0.
    *   Get `argv[1]` (value string) and `argv[2]` (mode string).
    *   **Parse Value**:
        *   Use `str::parse::<i32>()` or manual validation matching C's `parse_arg`.
        *   C Logic: First char must be `+`, `-`, or digit (`0-9`). Then parse. Check `end == text` (empty) or `\0` check. Check range `-99..=99`.
        *   Rust Approach: Since `i32::from_str` handles signs and digits, verify length/format constraints if necessary to match C's strictness against overflow during parsing (though `strtol` in C also overflows long). To be precise to C's `parse_arg`:
            1. Check `text.bytes().next()` is valid start char.
            2. Parse into `i64` first to check range `-99..=99`, then cast to `i32`. If out of range, fail.
    *   **Parse Mode**:
        *   Same as value but range `0..=1`. Parse into `u8`.
    *   **Error Handling**:
        *   If parsing fails at any stage (bad format, out of bounds), print `invalid` and exit 0.
    *   **Call Helper**:
        *   `let res = null_empty_list(value, mode);`
    *   **Output**:
        *   Match `res`:
            *   `Some(n)` => `println!("{n}")`
            *   `None` => `println!("invalid")`
    *   Exit 0.

3.  **Cleanup/Constraints**:
    *   No dynamic allocation needed for the logic itself (though `args()` allocates strings).
    *   Ensure `std::process::exit(0)` is called explicitly if not returning from main, though `main`'s return type usually handles exit status. The contract requires explicit exit 0 on invalid input, so `eprintln!` is **not** used; `println!("invalid")` then `std::process::exit(0)` or just `return` after printing is fine if `main` returns `()` (default exit code). To be safe and match C's `puts` + `return 0`, printing to stdout is key.

## Rust ownership and safety decisions

**C Pointers and UB:**
*   C uses `struct node *head = mode == 0 ? &first : NULL;`.
*   In mode 1, `head` is `NULL`. Accessing `head->value` is Undefined Behavior (Null Pointer Dereference).
*   **Rust Decision**: We represent the potential for "no valid node" using `Option<i32>`. The `head` pointer existence is modeled by the validity of the result. If `mode != 0`, we return `None`, effectively saying "there is no valid head node to read from."

**Memory Safety:**
*   No raw pointers (`*const`, `*mut`) or unsafe blocks are required in the safe Rust translation.
*   The temporary C struct `first` is stack-allocated. In Rust, the value `value + 12` is computed directly and stored in an `i32`. No object lifetime management is needed because we don't store a reference to it across function boundaries in a way that requires lifetime annotations for the *logic* correctness (the contract returns `Option<i32>`, not `Option<&Node>`).
    *   *Correction on Contract Requirement*: The contract says: "Represent the head as `Option<&Node>` and read the value only when a node is present."
    *   *Conflict Check*: The function signature is `fn(null_empty_list(value: i32, mode: u8) -> Option<i32>)`. It does **not** take or return nodes. It takes primitives. Therefore, "Represent the head as Option<&Node>" likely refers to the *internal logical structure* if this were part of a larger struct-based system, OR it implies that the *caller* might treat the result as representing the presence/absence of data. However, given the signature returns `Option<i32>`, we do **not** need to define a `Node` struct or manage references. We simply return the value if present, `None` otherwise. The "head" abstraction is collapsed into the optionality of the result.

**Input Types:**
*   `value`: `i32`. Must be checked against `-99..=99`.
*   `mode`: `u8`. Must be checked against `0, 1`.

**Bounds and Conversions:**
*   Parsing must ensure no overflow occurs during the string-to-number conversion. Using `i64` for intermediate parsing prevents panic on invalid large inputs before range checking.

## Boundary cases and verification

**Test Cases:**

1.  **Valid Mode 0 (Normal)**:
    *   Input: `"10 0"`
    *   Output: `22\n` (`Some(10 + 12)`)
    *   Branch: `mode == 0`, value in range.

2.  **Valid Mode 0 (Edge Values)**:
    *   Input: `"-99 0"` -> Output: `-87\n`
    *   Input: `"99 0"` -> Output: `111\n`
    *   Branch: Boundary of value range.

3.  **Invalid Mode (UB Repair)**:
    *   Input: `"50 1"`
    *   Output: `invalid\n`
    *   Reason: Contract mandates `None` for mode 1, which main maps to "invalid". C source has UB here.

4.  **Mode Out of Range**:
    *   Input: `"50 2"`
    *   Output: `invalid\n`
    *   Reason: Mode must be 0 or 1.

5.  **Value Out of Range**:
    *   Input: `"100 0"`
    *   Output: `invalid\n`
    *   Reason: Value > 99.

6.  **Invalid Format**:
    *   Input: `"abc 0"`
    *   Output: `invalid\n`
    *   Reason: Parsing fails.

7.  **Negative Sign Handling**:
    *   Input: `"-50 0"` -> `-38\n`
    *   Input: `"+50 0"` -> `62\n` (C `strtol` handles `+`, Rust `parse` handles `+`)

8.  **Empty Arguments**:
    *   Input: `" 0"` or `"50 "`
    *   Output: `invalid\n`
    *   Reason: Empty string parsing fails.

9.  **Wrong Argument Count**:
    *   Input: `"50"`
    *   Output: `invalid\n`
    *   Reason: `argc != 3`.

**Verification Properties:**
*   The helper must return `None` for all invalid modes and out-of-bounds values.
*   The helper must return `Some(value + 12)` only for valid range and mode 0.
*   No panics occur within the helper for any input, as bounds are checked before arithmetic or logic that might be problematic (though simple addition won't panic on valid inputs).
*   Main must exit with code 0 in all cases.
