## Rust interface

The program exposes a single public function defined in the contract:

```rust
pub fn uaf_removed_front(value: i32, mode: u8) -> Option<i32>
```

**Call Graph:**
1.  `main` reads `argv[1]` and `argv[2]`.
2.  `main` parses these strings into `i32` (value) and `u8` (mode).
3.  If parsing fails, `main` prints `"invalid"` and exits 0.
4.  If parsing succeeds, `main` calls `uaf_removed_front(value, mode)`.
5.  If `uaf_removed_front` returns `Some(res)`, `main` prints `res` followed by a newline.
6.  If `uaf_removed_front` returns `None`, `main` prints `"invalid"` (though the contract says `None` is for out-of-range inputs, and `main` already validates range, this path is technically unreachable in valid execution but required by the function signature).

**Responsibilities:**
*   **Parsing**: Handled entirely in `main` using standard library string methods. Must mimic C's `parse_arg` strictness (base-10, no trailing chars, strict bounds).
*   **Computation**: Encapsulated in `uaf_removed_front`.
*   **Synchronization**: None required (single-threaded logic described).
*   **Output**: Handled in `main` via `std::io::stdout`.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   Each argument is a base-10 integer string.
*   Optional leading `'+'` or `'-'`.
*   No whitespace allowed before, after, or within the number.
*   No partial reads or stdin usage; strictly CLI args.

**Validation Logic (mimicking `parse_arg`):**
1.  Check `argc == 3`. If not, print `"invalid"`, exit 0.
2.  For each arg string `s`:
    *   If first char is not `'+'`, `'-'`, or in `'0'..='9'`, fail.
    *   Parse using `i64::from_str_radix(s, 10)`. Note: C uses `long` (usually 64-bit on Linux/64-bit, 32-bit on Windows). To match C's `strtol` behavior safely across platforms without overflow ambiguity during parsing before casting to `int`, we should parse as `i64` then clamp/check against `i32` limits.
    *   Check if entire string was consumed (no trailing garbage).
    *   Check bounds: `-99 <= value <= 99` for first arg, `0 <= mode <= 1` for second.
3.  Any failure in parsing or bounds check prints `"invalid"`, exits 0.

**Computation Behavior:**
*   **Mode 0 (Defined)**:
    *   Logic: Create a node with value `value - 1`. Link it to a tail node with value `0`. Remove the head node. Return `head->value + tail->value` which is `(value - 1) + 0`.
    *   Result: `Some(value - 1)`.
*   **Mode 1 (Undefined in C, Repaired in Rust)**:
    *   C behavior: Free the removed node, then read its value (UAF).
    *   Contract Requirement: Use the result `(value - 1)` for the repaired Rust mode.
    *   Result: `Some(value - 1)`.
*   **Out of Range Inputs**:
    *   If `value` is not in `[-99, 99]` OR `mode` is not `0` or `1`, `uaf_removed_front` must return `None`.

**Output:**
*   Success (`Some(v)`): Print `{v}\n` to stdout.
*   Failure/Invalid (`None` or parse error): Print `"invalid\n"` to stdout.
*   Exit Status: Always `0`.
*   Stderr: Empty (C code only prints to stderr on malloc failure, which we simulate as a panic or handled error if it occurs, but contract says "exit zero with empty stderr" for the main paths).

## Step-by-step implementation

1.  **Main Entry**: Create `fn main()`.
2.  **Argument Check**:
    *   Get arguments via `std::env::args()`.
    *   Check if `.len() == 3`. If not, `print_invalid(); return;`.
    *   Extract `argv1` and `argv2`.
3.  **Parsing Helper**: Implement `fn parse_strict_int(s: &str, min: i64, max: i64) -> Option<i64>`.
    *   Check first char: if not (`+` or `-` or digit), return `None`.
    *   Use `s.parse::<i64>()`. If error, return `None`.
    *   Check if the parser consumed the whole string. Since `str::parse` allows trailing whitespace? No, `i64::from_str` requires strict matching of digits/whitespace? Actually `FromStr` for integers in Rust stops at the first invalid character but does *not* error on trailing characters unless you check `s.trim() == &parsed_str.to_string()`? No, standard `str::parse` returns `Err` if there is *any* trailing data that isn't whitespace? Let's check: ` "123abc".parse::<i64>()` returns `Err`. So `str::parse` is strict enough regarding trailing garbage.
    *   Check bounds: if `val < min || val > max`, return `None`.
    *   Return `Some(val)`.
4.  **Parse Args**:
    *   `value_long = parse_strict_int(argv1, -99, 99)?` or handle None.
    *   `mode_long = parse_strict_int(argv2, 0, 1)?` or handle None.
    *   If either is `None`, call `print_invalid()`.
    *   Cast to expected types: `value: i32 = value_long as i32`, `mode: u8 = mode_long as u8`. (Cast is safe because bounds are checked).
5.  **Call Core Logic**:
    *   `result = uaf_removed_front(value, mode)`.
6.  **Output Result**:
    *   If `result.is_some()`, print `{}`.
    *   If `result.is_none()`, call `print_invalid()`.

**`uaf_removed_front` Implementation:**
1.  **Validation**:
    *   If `value < -99 || value > 99` or `mode > 1`, return `None`.
2.  **Computation (Mode 0)**:
    *   The C code does: `head->value = value - 1`. `tail->value = 0`. `result = removed->value + head->value`.
    *   In Rust, we don't need actual nodes for Mode 0. We just compute the arithmetic result directly to avoid UAF and allocation overhead, matching the mathematical outcome.
    *   Wait, the contract says "Transfer ownership... or copy its value out". The C code returns `removed->value + head->value`. Since `tail` is always 0, the sum is just `removed->value`.
    *   So, `let head_val = value - 1;`.
    *   Return `Some(head_val)`.
3.  **Computation (Mode 1)**:
    *   C does `free(removed); return removed->value + head->value;` (UAF).
    *   Contract says: "Use the result above for the repaired Rust mode." The "result above" refers to the general rule: "Both modes return the removed front item's value, which is the input minus 1."
    *   So, return `Some(value - 1)`.

## Rust ownership and safety decisions

*   **Memory Management**: The C code uses `malloc`/`free`. In safe Rust, we do not need to simulate this manually for Mode 0 because the result is deterministic and simple. For Mode 1, we explicitly avoid the UAF by simply returning the computed value before any "deletion" would occur, effectively modeling the *intended* logic if it were safe.
*   **Types**:
    *   `value`: `i32`. The contract bounds are small (`-99` to `99`), so `i8` could suffice, but we keep `i32` to match C's `int` and the function signature.
    *   `mode`: `u8`. Matches C's implicit int range 0/1.
*   **Parsing Safety**: Use `i64` for intermediate parsing to prevent overflow during `strtol` before bounds check, mirroring C's `long` usage. Cast to `i32` only after bounds verification.
*   **Arithmetic**: `value - 1`. Since `value >= -99`, `value - 1 >= -100`, which fits in `i32`. No overflow risk.
*   **Ownership**: `uaf_removed_front` takes values by copy (`i32`, `u8`). No lifetimes involved.

## Boundary cases and verification

1.  **Min/Max Value (Mode 0)**:
    *   Input: `-99 0`. Expected: `Some(-100)`. Branch: Low bound check.
    *   Input: `99 0`. Expected: `Some(98)`. Branch: High bound check.
2.  **Min/Max Mode**:
    *   Input: `50 0`. Expected: `Some(49)`.
    *   Input: `50 1`. Expected: `Some(49)` (Repaired behavior).
3.  **Out of Range Inputs**:
    *   Input: `-100 0`. Expected: `"invalid"`. Branch: Value < -99.
    *   Input: `100 0`. Expected: `"invalid"`. Branch: Value > 99.
    *   Input: `50 2`. Expected: `"invalid"`. Branch: Mode > 1.
4.  **Parsing Edge Cases**:
    *   Input: `+50 0`. Expected: `Some(49)`. C allows `+`.
    *   Input: `-50 0`. Expected: `Some(-51)`.
    *   Input: `50 0 `. (Trailing space). Expected: `"invalid"`. `str::parse` handles this by returning Err.
    *   Input: `abc def`. Expected: `"invalid"`.
5.  **Undefined Behavior Path**:
    *   Mode 1 is strictly for demonstration of the contract's repair requirement. The verifier should check that `uaf_removed_front(10, 1)` returns `Some(9)`, matching the mathematical definition `value - 1`, despite C having UAF.
