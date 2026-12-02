## Rust interface

The crate root must expose exactly one public function and a `main` entry point.

**Public Helper:**
```rust
pub fn double_free_nested_cleanup(value: i32, mode: u8) -> Option<i32>
```
*   **Purpose**: Encapsulates the algorithmic logic while enforcing safety invariants (no double-free). It handles input validation internally for Kani compatibility but relies on the caller (CLI) for standard I/O.
*   **Ownership**: The function creates an internal container that owns a child resource. Upon return, the container is dropped, ensuring the child is freed exactly once.

**CLI Entry:**
```rust
fn main() {
    // 1. Parse CLI args: "VALUE MODE"
    // 2. Call double_free_nested_cleanup(value, mode)
    // 3. Print result or "invalid"
}
```
*   **Parsing**: Handled in `main` using `std::str::FromStr` or manual validation matching C's `parse_arg`.
*   **Computation**: Occurs inside `double_free_nested_cleanup`.
*   **Synchronization**: None required (single-threaded logic).
*   **Output**: Stdout for results/errors, exit status 0 always.

## Observable behavior

**Input Consumption:**
1.  Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
2.  Arguments are base-10 signed integers.
3.  `VALUE` range: `-99..=99`.
4.  `MODE` range: `0..=1`.
5.  Leading signs (`+`, `-`) and digits only. No whitespace inside or between tokens (parsed as separate argv entries).

**Validation Rules (CLI):**
*   If `argc != 3`: Invalid.
*   If `VALUE` parses to outside `-99..=99`: Invalid.
*   If `MODE` parses to outside `0..=1`: Invalid.
*   If parsing fails (non-digit, empty, trailing chars): Invalid.

**Output Behavior:**
*   **Success**: Prints the integer result followed by `\n`. Exit status 0.
*   **Invalid Input/Return None**: Prints `invalid` followed by `\n`. Exit status 0.
*   **Stderr**: Always empty in this translation (C code uses `fputs` only on `malloc` failure, which is replaced by idiomatic Rust panic or unchecked allocation failure which is rare/impossible for these small sizes in typical environments, but we will treat allocation as infallible for the helper's scope or panic if it fails, though `Option` return suggests logical failure). *Correction*: The contract says "empty stderr" for invalid paths. We ensure `eprintln!` is not called for validation errors.

**Repaired Behavior:**
*   In C `mode == 1`, the code performs a double-free (`free(child)` after `destroy(box)`). This is Undefined Behavior.
*   The Rust contract requires a defined result: `Some(4 * value)`. The "repair" is simply not freeing `child` twice. Since Rust enforces unique ownership, `child` cannot be accessed after the container is dropped.

## Step-by-step implementation

1.  **Define Structs and Helper Logic**:
    *   Create a struct `Container` holding `Box<i32>` (representing the child).
    *   Implement `double_free_nested_cleanup(value: i32, mode: u8) -> Option<i32>`.
    *   **Validation Step**: Inside the helper, check if `value < -99 || value > 99` or `mode > 1`. If true, return `None`.
        *   *Note*: While the CLI also validates, Kani may call this with out-of-bounds values. The contract explicitly states: "reject values outside `-99..=99` and modes other than 0 or 1 with `None`".

2.  **Compute Logic**:
    *   If validation passes:
        *   Allocate `child`: Use `Box::new(4i32 * value)`. This replaces `allocate(sizeof *box->child)` and manual pointer arithmetic.
        *   Store in `Container`: Let `container = Container { child }`.
        *   Read result: `result = *container.child`.
        *   **Safety/Repaired Behavior**: Return `Some(result)`.
            *   In C `mode == 1`, it tries to `free(child)` again. In Rust, when `container` goes out of scope at the end of the function (or explicitly before return if written that way), `child` is dropped exactly once via `Drop::drop`.
            *   Crucially, we **do not** attempt to manually drop or free memory based on `mode`. The ownership semantics prevent double-free.

3.  **CLI Parsing**:
    *   In `main`, access `std::env::args()`.
    *   Check length is 3 (program name + 2 args). If not, print "invalid\n" and exit(0).
    *   Parse `argv[1]` to `i32`:
        *   Use `str.parse::<i32>()` or manual check matching C's `parse_arg`.
        *   Manual check logic: Check first char is digit, `+`, or `-`. Then parse. Then check bounds `-99..=99`. If fail, print "invalid\n" and exit(0).
    *   Parse `argv[2]` to `u8`:
        *   Use `str.parse::<u8>()` or manual check.
        *   Check bounds `0..=1`. If fail, print "invalid\n" and exit(0).

4.  **Execution and Output**:
    *   Call `double_free_nested_cleanup(value, mode)`.
    *   If `Some(val)`, print `val` followed by `\n`.
    *   If `None`, print `invalid` followed by `\n`.
    *   Exit with status 0.

## Rust ownership and safety decisions

1.  **Memory Management**:
    *   C uses `malloc`/`free` for pointers. Rust uses `Box<i32>` for heap-allocated integers.
    *   The `Container` struct holds a `Box<i32>`.
    *   When `Container` is dropped, `Box<i32>` is automatically freed. This ensures single free.
    *   **No raw pointers**: We do not use `*mut i32` or `std::ptr::drop_in_place`. The contract's "double-free" bug is avoided by design through ownership types.

2.  **Invalid State Representation**:
    *   C returns an int and relies on external validation for bounds. It has UB in mode 1.
    *   Rust returns `Option<i32>`. `None` represents the rejected state (invalid value/mode).
    *   The helper must strictly adhere to the bounds check `-99..=99` and `mode == 0 || mode == 1` before attempting any "allocation" (Box creation) or logic.

3.  **Type Conversions**:
    *   `i32` arithmetic `4 * value` can overflow if `value` is large, but bounds are restricted to `-99..=99`. $4 \times 99 = 396$, well within `i32::MAX`. No overflow checks needed for valid inputs.

4.  **Trait Imports**:
    *   `std::env::args`
    *   `std::process::exit` (optional, can use `return` or let main finish with implicit exit code 0, but explicit is clearer for CLI contract).
    *   `std::str::FromStr` (if using `.parse()`).

## Boundary cases and verification

**Helper (`double_free_nested_cleanup`) Tests:**
1.  **Normal Success**: `value=10, mode=0` -> `Some(40)`.
2.  **Negative Value**: `value=-5, mode=1` -> `Some(-20)`.
3.  **Boundary Value**: `value=99, mode=0` -> `Some(396)`.
4.  **Lower Boundary**: `value=-99, mode=0` -> `Some(-396)`.
5.  **Mode 1 (Repaired)**: `value=10, mode=1` -> `Some(40)`. (No crash/UB).
6.  **Invalid Value (Too High)**: `value=100, mode=0` -> `None`.
7.  **Invalid Value (Too Low)**: `value=-100, mode=0` -> `None`.
8.  **Invalid Mode**: `value=10, mode=2` -> `None`.
9.  **Zero Values**: `value=0, mode=0` -> `Some(0)`.

**CLI Tests:**
1.  **Valid Args**: `./prog 10 0` -> Prints "40\n", exit 0.
2.  **Invalid Mode (String)**: `./prog 10 2` -> Prints "invalid\n", exit 0.
3.  **Missing Arg**: `./prog 10` -> Prints "invalid\n", exit 0.
4.  **Non-Integer**: `./prog abc 0` -> Prints "invalid\n", exit 0.
5.  **Out of Bounds Integer**: `./prog 100 0` -> Prints "invalid\n", exit 0.
6.  **Leading Plus**: `./prog +10 0` -> Should parse as 10? C's `parse_arg` allows leading `+`. Rust's `str.parse::<i32>()` also allows `+`. Ensure behavior matches C (accepts `+`).
7.  **Trailing Whitespace in Arg**: `./prog "10 " 0` -> `parse` usually fails on trailing space if strict, or succeeds depending on impl. C's `strtol` stops at non-digit. `end != '\0'` check in C rejects trailing whitespace. Rust `FromStr` is stricter by default (requires full string match). If we use `.parse()`, `"10 "` returns Err. This matches the intent of "no whitespace".
8.  **Empty String**: `./prog "" 0` -> Invalid.

**Properties to Verify:**
*   No double-free warnings in debug builds or sanitizers (though sanitizer might not catch logical double-free if memory is reused, Rust's borrow checker prevents it at compile time).
*   Exit status is always 0.
*   Stderr is empty.
