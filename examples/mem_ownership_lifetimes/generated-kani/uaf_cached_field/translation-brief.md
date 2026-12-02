## Rust interface

The program must expose the following function at crate root and call it from `main`:

```rust
pub fn uaf_cached_field(value: i32, mode: u8) -> Option<i32>
```

**Call Graph:**
1.  `main` parses `argv[1]` (value) and `argv[2]` (mode).
2.  If parsing fails or values are out of range, print `invalid` and exit 0.
3.  Call `uaf_cached_field(value, mode)`.
4.  If result is `Some(score)`, print `score` on its own line.
5.  If result is `None`, print `invalid` on its own line.
6.  Exit with status 0.

**Responsibility Mapping:**
*   **Parsing**: `main` (using standard library `str::parse`).
*   **Validation**: `uaf_cached_field` (range checks for value `-99..=99` and mode `0..=1`).
*   **Computation**: `uaf_cached_field` (`3 * value`).
*   **Synchronization**: None required (single-threaded).
*   **Output**: `main` (via `std::io::Write::write_all` or `println!`).

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   Each argument is parsed as a base-10 integer.
*   **Format**: Optional leading `+` or `-`, followed by digits `[0-9]+`. No whitespace inside the number.
*   **Limits**:
    *   Value: `-99` to `99` inclusive.
    *   Mode: `0` to `1` inclusive (as `u8`).
*   **Invalid Input**:
    *   Non-integer text, empty string, partial integer (trailing characters), or out-of-range integers return `None`.
    *   Wrong argument count (`argc != 3`) results in "invalid" output.
*   **EOF/Trailing Data**: Handled by CLI argument passing; the parser must reject strings with non-terminating characters after the number.

**Output & Exit Status:**
*   **Success (Valid input, computed score)**: Print `<score>\n` to stdout. Exit 0. Empty stderr.
    *   Example: Input `10 0` -> Output `30\n`.
    *   Example: Input `-5 1` -> Output `-15\n`.
*   **Rejection (Invalid input/range)**: Print `invalid\n` to stdout. Exit 0. Empty stderr.
    *   Example: Input `100 0` -> Output `invalid\n`.
    *   Example: Input `10 2` -> Output `invalid\n`.
    *   Example: Input `abc def` -> Output `invalid\n`.

**Repaired Behavior:**
*   C Mode 1 has Undefined Behavior (dereferencing freed pointer).
*   Rust contract specifies: Return `3 * value` regardless of mode, provided inputs are valid. The "cache" is simply the computed value stored in a local variable or return value, ensuring safety.

## Step-by-step implementation

1.  **Implement `uaf_cached_field`**:
    *   Input: `value: i32`, `mode: u8`.
    *   Validation:
        *   Check if `value < -99 || value > 99`. If true, return `None`.
        *   Check if `mode > 1`. If true, return `None`.
    *   Computation:
        *   Calculate `score = value.checked_mul(3)`.
        *   Since range is `-99..=99`, `3 * value` fits in `i32` without overflow. However, use `checked_mul` for safety or explicit assertion if performance is critical (but standard library allows safe unchecked ops if bounds are guaranteed). Let's stick to safe: `value * 3`.
        *   Return `Some(score)`.

2.  **Implement `main`**:
    *   Import `std::env; std::process; std::io::Write; std::str::FromStr`.
    *   Get arguments: `let args: Vec<String> = env::args().collect();`.
    *   Check length: If `args.len() != 3`, write `invalid` to stdout, flush, return.
    *   Parse value:
        *   `i32::from_str(&args[1]).map_err(|_| ())?`
        *   Let this be `val`.
    *   Parse mode:
        *   `u8::from_str(&args[2]).map_err(|_| ())?`
        *   Let this be `mod_val`.
    *   Call `result = uaf_cached_field(val, mod_val);`.
    *   Output:
        *   If `result.is_some()`, print `result.unwrap()` followed by newline.
        *   Else, print `invalid` followed by newline.
    *   Flush stdout (if not using `println!` which auto-flushes in most cases, but explicit flush is safer for CLI tools).
    *   Return `process::exit(0)`.

**Pseudocode for `uaf_cached_field`:**
```rust
pub fn uaf_cached_field(value: i32, mode: u8) -> Option<i32> {
    if value < -99 || value > 99 {
        return None;
    }
    if mode > 1 {
        return None;
    }
    // Computed score is independent of mode for the safe Rust version
    Some(value * 3)
}
```

## Rust ownership and safety decisions

**C vs. Rust Memory Model:**
*   **C**: Allocates a `struct measurement` on heap via `malloc`. Stores a pointer to the `score` field (`const int *cached`). In Mode 1, frees the record and dereferences `cached` (UAF). In Mode 0, dereferences `cached` then frees.
*   **Rust**: No heap allocation required for the "cache". The score is an `i32` copy. Ownership is trivial: the value is created in the stack frame (or register) and returned by value.
    *   `value: i32` is passed by value.
    *   `mode: u8` is passed by value.
    *   Return `Option<i32>` uses an enum representation that does not allocate.

**Types and Traits:**
*   Use `std::str::FromStr` for parsing.
*   Use `std::env::args()` for CLI args.
*   Use `std::io::stdout().lock().write_all()` for buffered output (preferred in high-performance or strict output control contexts) or `println!`.

**Bounds and Conversion:**
*   `value` range `-99..=99` ensures `value * 3` is within `-297..=297`, well within `i32::MIN..=i32::MAX`. No overflow checks are strictly necessary, but good practice to ensure logic correctness.
*   `mode` is `u8`. Comparison `mode > 1` covers modes `2..=255`.

**Safety Guarantees:**
*   By returning the computed value directly instead of simulating a pointer into a freed struct, we eliminate the UAF completely. The contract explicitly allows this repair for Mode 1.

## Boundary cases and verification

**Test Cases:**

| Input (Value Mode) | Expected Output | Branch/Invariant |
| :--- | :--- | :--- |
| `0 0` | `0` | Zero value, valid mode. |
| `99 0` | `297` | Max value, valid mode. |
| `-99 1` | `-297` | Min value, invalid C path (UAF), valid Rust path. |
| `10 1` | `30` | Positive value, repaired UAF path. |
| `100 0` | `invalid` | Value out of range (>99). |
| `-100 0` | `invalid` | Value out of range (<-99). |
| `10 2` | `invalid` | Mode out of range. |
| `10 255` | `invalid` | Mode out of range (u8 max). |
| `abc 0` | `invalid` | Non-integer value. |
| `10 def` | `invalid` | Non-integer mode. |
| `10 01` | `invalid` | Leading zero allowed? `u8::from_str("01")` is `1`. Wait, contract says "no whitespace". Does it allow leading zeros? `strtol` allows them. Rust `from_str` allows them. The C code uses `strtol`, which parses `010` as octal **only if prefix is `0x` or `0`**? No, `strtol(text, &end, 10)` forces base 10. So `010` is `10`. Rust `from_str` also parses `010` as `10`. Consistent. |
| `+10 +1` | `30` | Explicit positive signs. |
| `-10 -1` | `invalid` | Mode `-1` is not valid u8 input for `from_str`? No, `i32::from_str("-1")` works, but mode is `u8`. Parsing string `"-1"` into `u8` fails in Rust. C `parse_arg` checks `*text != '-'` as first char, then calls `strtol`. Wait. C `parse_arg`: if `*text == '-'`, it proceeds to `strtol`. `strlong` with base 10 handles negative numbers. But the mode parameter is `int *out` in C, cast to `u8` in Rust signature. In C, `-1` passed as mode would be stored in `int mode`. Then passed to `compute`. In Rust, we parse `u8`. Parsing `-1` as `u8` fails at parse time. This is a divergence? |
| **Correction on Mode Parsing**: | | |
| The C code: `parse_arg(argv[2], 0, 1, &mode)`. If user inputs `-1`, `strtol` returns `-1`. `value < minimum (-1 < 0)` check in `parse_arg` rejects it. Returns 0. `main` prints "invalid". |
| Rust code: `u8::from_str("-1")` returns `Err(ParseIntError)`. Map to error -> "invalid". Result is consistent. |

**Verification Properties:**
*   Ensure `stderr` is empty on all paths. Do not use `eprintln!` or `panic!` that dumps to stderr in normal flow. Only exit normally.
*   Ensure `stdout` line endings are `\n`.
*   Verify that `mode 1` behaves identically to `mode 0` for valid inputs (both return `3 * value`).
