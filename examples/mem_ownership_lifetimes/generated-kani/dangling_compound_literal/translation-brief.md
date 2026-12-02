## Rust interface

The program must expose a single public function with the following signature:

```rust
pub fn dangling_compound_literal(value: i32, mode: u8) -> Option<i32>
```

**Callers and Flow:**
*   **`main` function**: Must be the entry point of the standalone Rust 2021 binary.
*   **Argument Parsing**: Handled in `main` (or a private helper). It reads `std::env::args`, validates exactly two arguments exist, parses them as base-10 integers within strict bounds (`-99..=99` for value, `0..=1` for mode), and passes them to `dangling_compound_literal`.
*   **Computation**: The core logic resides in `dangling_compound_literal`. It constructs a temporary owned pair, performs conditional arithmetic based on the `mode`, and returns the result wrapped in `Some`.
*   **Output**: `main` prints the result of `dangling_compound_literal` using `println!`. If the input is invalid or the function returns `None`, it prints `"invalid"`.

## Observable behavior

**Input Consumption:**
*   The program consumes command-line arguments from `std::env::args()`.
*   It expects exactly **2** arguments.
*   Each argument is a base-10 integer string, optionally prefixed with `+` or `-`.
*   **Validation Rules (mirroring C's `parse_arg`):**
    *   The first character must be `+`, `-`, or `0-9`.
    *   The entire string must be consumed by the parser (no trailing whitespace or characters).
    *   The parsed integer must fall within `[minimum, maximum]`.
    *   Value bounds: `-99` to `99`.
    *   Mode bounds: `0` to `1`.

**Output and Exit Codes:**
*   **Success (Valid Input)**:
    *   Computes the result.
    *   Prints the integer result on its own line (`println!("{}", result)`).
    *   Exits with status code `0`.
    *   Standard error (`stderr`) is empty.
*   **Invalid Input / Contract Violation**:
    *   If argument count is not 3 (program name + 2 args), or if parsing fails for either arg, or if the Rust function returns `None` (though with correct validation in main, this case is technically unreachable unless internal logic changes, but the contract says return `None` for out-of-bounds).
    *   Prints `"invalid"` on its own line.
    *   Exits with status code `0`.
    *   Standard error (`stderr`) is empty.

**Computation Logic:**
*   **Mode 0**: Returns `value - 1`.
*   **Mode 1**: The C code has undefined behavior because it accesses a compound literal after its scope ends. The Rust contract explicitly **repairs** this by returning `value + 4`. This is implemented using valid, owned temporaries.

## Step-by-step implementation

1.  **Main Entry and Argument Validation**:
    *   Import `std::env` and `std::process`.
    *   Get arguments via `std::env::args_os()` or `std::env::args()`. Since inputs are digits/signs, `args()` is sufficient.
    *   Check if the iterator length is exactly 3 (index 0 is program name). If not, print `"invalid"` and exit 0.
    *   Extract `arg1` (value string) and `arg2` (mode string).

2.  **Parsing Arguments**:
    *   Implement a helper or inline logic to parse each string into an `i32`.
    *   **Validation Steps** (equivalent to C's `parse_arg`):
        1.  Check first char: Must be `+`, `-`, or in `'0'..='9'`. If not, return failure.
        2.  Parse using `i32::from_str()` or manual loop. Since `i32::from_str` handles signs but doesn't restrict length/trailing chars implicitly via bounds in the same way, explicit checking is safer for strict contract adherence:
            *   Actually, `str.parse::<i32>()` is robust enough if we check bounds afterwards, provided we ensure no trailing non-whitespace. The C code checks `*end != '\0'`.
            *   Rust equivalent: Try `let val: i32 = s.parse()?`. If Err, fail.
            *   Check if the string representation matches the parsed value? No, that's too complex. Instead, rely on `parse` succeeding and then check bounds.
            *   Wait, C checks `end == text` (no digits) and `*end != '\0'` (trailing garbage). `i32::from_str` parses as much as possible? No, it fails if not a complete number. However, "12a" might parse as 12 in some libc strtoxs depending on flags, but `strtol` with base 10 stops at non-digit. Rust's `parse` requires the *entire* string to be valid for standard integer parsing? Actually, `"123a".parse::<i32>()` returns `Err`. So `parse` handles the "trailing garbage" check effectively for standard inputs.
            *   **Refinement**: To strictly mimic C's behavior where `-99` is valid but `100` is invalid:
                1.  Attempt `s.parse::<i32>()`.
                2.  If error, return invalid.
                3.  Check if result is within `[min, max]`.
    *   Parse `value`: Range `[-99, 99]`.
    *   Parse `mode`: Range `[0, 1]`.

3.  **Compute Logic (`dangling_compound_literal`)**:
    *   Define an internal struct (optional, but cleaner) or just use tuples. The C code uses a `struct pair` for the "compound literal" simulation.
    *   **Step A**: Create `stable` equivalent: `(reading: i32, offset: i32)` where `offset = -1`.
    *   **Step B**: Check `mode`.
        *   If `mode == 0`: Select `stable`.
        *   If `mode == 1$: Create a new temporary pair `(reading: value, offset: 4)`. This simulates the compound literal. In Rust, this is just a local variable or tuple that lives until the end of the statement/block.
    *   **Step C**: Calculate `result = selected.reading + selected.offset`.
        *   Note: The C code does signed addition. Rust `i32` addition is safe and wraps on overflow by default in debug? No, release is wrap, debug is panic. The contract implies standard integer behavior. Given the small range of inputs (`-99..99`) and offsets (`-1`, `4`), overflow is impossible for valid modes.
    *   **Step D**: Return `Some(result)`.

4.  **Output Formatting**:
    *   Call `dangling_compound_literal(value, mode)`.
    *   Use `match` or `if let` on the result:
        *   If `Some(val)`, print `val`.
        *   If `None` (which shouldn't happen if validation in main is correct, but contract requires it), print `"invalid"`.

5.  **Exit**:
    *   The program ends normally, exiting with code 0.

## Rust ownership and safety decisions

**Pointer and Memory Management:**
*   **C Source Issue**: The C code `selected = &(struct pair){...}` creates a pointer to a temporary (compound literal) that dies at the end of the full expression. Accessing it later is Undefined Behavior.
*   **Rust Solution**: Rust's ownership model prevents this specific class of dangling pointer errors naturally.
    *   We do not need raw pointers (`*const` or `*mut`).
    *   We use stack-allocated tuples or a simple struct `{ reading: i32, offset: i32 }`.
    *   In Mode 1, we instantiate the pair locally in the `if` block. Because Rust's lifetimes and scope rules are static, we cannot accidentally access invalid memory after the block ends if we follow the pattern of copying or returning the value before the drop.
    *   The "repaired" behavior simply computes the values `(value + 4)` using local variables that exist long enough to be added.

**Ownership Flow:**
*   `value` and `mode` are copied/primitive types (`i32`, `u8`).
*   The intermediate pair data is owned by local bindings.
*   No heap allocations (`Box`, `Vec`) are needed.
*   No external resource management (files, network) is involved.

**Type Conversions and Bounds:**
*   Input strings are parsed from `&str` to `i32`.
*   `u8` mode is checked against `0` and `1`.
*   All arithmetic is on `i32`. No implicit width changes that could cause truncation issues since inputs are small.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0**:
    *   Input: `50 0`
    *   Expected Output: `49` (`50 - 1`)
    *   Branch: `mode == 0` path in `dangling_compound_literal`.

2.  **Valid Mode 1 (Repaired)**:
    *   Input: `50 1`
    *   Expected Output: `54` (`50 + 4`)
    *   Branch: `mode == 1` path in `dangling_compound_literal`. Exercises the "compound literal" replacement logic.

3.  **Boundary Values (Value)**:
    *   Input: `-99 0` -> Output: `-100`
    *   Input: `99 1` -> Output: `103`
    *   Input: `-100 0` -> Output: `invalid` (Range check fail)
    *   Input: `100 0` -> Output: `invalid` (Range check fail)

4.  **Boundary Values (Mode)**:
    *   Input: `50 -1` -> Output: `invalid` (Mode range fail)
    *   Input: `50 2` -> Output: `invalid` (Mode range fail)

5.  **Sign Handling**:
    *   Input: `-5 -3` -> Output: `invalid` (Second arg fails mode check or parse if interpreted as negative number but mode only accepts 0/1). Note: C's `parse_arg` for mode allows `+` and `-`. If input is `-5`, it parses to -5. Then range check `0 <= val <= 1` fails.
    *   Input: `+5 0` -> Output: `4`

6.  **Empty/Truncated Input**:
    *   Input: `` (empty string) -> Parses as empty? C checks first char. Rust `parse` on `""` returns Err. Output: `invalid`.
    *   Input: `1` (missing second arg) -> Output: `invalid` (Arg count check).

7.  **Non-numeric Characters**:
    *   Input: `abc 0` -> Output: `invalid`.
    *   Input: `50 abc` -> Output: `invalid`.

**Verification Properties:**
*   The function `dangling_compound_literal` must return `None` if the contract's preconditions on `value` and `mode` are not met. However, since `main` validates these before calling, this branch is defensive.
*   The "undefined behavior" path of Mode 1 in C is strictly repaired by using a safe, scoped variable or tuple that lives until the addition is performed. The result must be deterministically `value + 4`.
