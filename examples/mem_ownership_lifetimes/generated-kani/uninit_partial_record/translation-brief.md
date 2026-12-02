## Rust interface

The program must expose exactly one public function at the root level:

```rust
pub fn uninit_partial_record(value: i32, mode: u8) -> Option<i32>
```

**Callers and Responsibilities:**
- **`main`**: Parses command-line arguments (`argv[1]`, `argv[2]`) using standard library parsing functions. Calls `uninit_partial_record`. Prints the result to stdout (integer if `Some`, `"invalid"` if `None` or parse error). Exits with status 0 in all paths.
- **Input Parsing**: Must handle exactly two arguments. No whitespace inside numbers. Optional leading sign (`+`/`-`). Base-10 integers.
- **Validation**:
    - `value`: Range `[-99, 99]`.
    - `mode`: Range `[0, 1]`.
    - If parsing fails or ranges are exceeded, the program prints `"invalid"` and exits 0.
- **Computation**: Performed by `uninit_partial_record`.
- **Output**: Single line to stdout. No stderr output ever.

## Observable behavior

**Input Consumption:**
- Reads `argv[1]` (value) and `argv[2]` (mode).
- Argument count must be exactly 3 (including program name). If not, print `"invalid"`.
- Each argument is parsed as a signed decimal integer.
- Delimiters: The string must end immediately after the last digit (no trailing whitespace, newlines, or characters allowed inside the arg string itself, though `argv` strings typically don't contain them unless explicitly passed).

**Parsing Rules:**
- Leading `+` or `-` is allowed.
- No leading zeros are forbidden by the C code (`strtol` handles them, but standard parsing allows them), but the contract implies standard base-10 integer interpretation.
- If `parse_arg` returns false (invalid format, out of bounds, or non-numeric chars), the program outputs `"invalid"`.

**Output and Exit Status:**
- **Success (`Some(i32)`)**: Print the integer followed by a newline. Exit 0.
- **Failure (`None` or Parse Error)**: Print `"invalid"` followed by a newline. Exit 0.
- **Edge Case (Mode 1 in C)**: The C source has undefined behavior when `mode == 1`. The contract specifies a **repaired** result: return `None`.

**Specific Behaviors:**
- `value = -99`, `mode = 0` -> `"-102\n"`
- `value = 99`, `mode = 0` -> `"96\n"`
- `value = 0`, `mode = 1` -> `"invalid"` (due to contract repair of UB)
- `argc != 3` -> `"invalid\n"`
- `argv[1] = "100"` (out of bounds) -> `"invalid\n"`
- `argv[2] = "2"` (out of bounds) -> `"invalid\n"`
- `argv[1] = "+5"` -> `value = 5`.

## Step-by-step implementation

1.  **Entry Point (`main`)**:
    - Access `std::env::args()`.
    - Collect arguments into a vector or iterator.
    - Check if the number of arguments is exactly 3 (program name + 2 values). If not, print `"invalid"` and return `process::exit(0)`.
    - Extract `arg1` (string for value) and `arg2` (string for mode).

2.  **Parse `value`**:
    - Parse `arg1` as `i32`. Use `arg1.parse::<i32>()`.
    - Check for parse errors. If error, print `"invalid"` and exit 0.
    - Check range: `if value < -99 || value > 99`, print `"invalid"` and exit 0.

3.  **Parse `mode`**:
    - Parse `arg2` as `u8`. Use `arg2.parse::<u8>()`.
    - Check for parse errors. If error, print `"invalid"` and exit 0.
    - Check range: `if mode > 1`, print `"invalid"` and exit 0. (Note: `u8` parses positive integers; negative mode is impossible here unless parsed as i32 first, but contract says `u8` mode).

4.  **Compute (`uninit_partial_record`)**:
    - Call `uninit_partial_record(value, mode)`.
    - Inside the function:
        - If `mode == 0`:
            - Calculate result as `value.checked_sub(3)`. Since `value >= -99`, `value - 3` cannot underflow `i32::MIN` (min -99 - 3 = -102, far from -2^31). However, use `wrapping_sub` or checked arithmetic to be safe and explicit, though standard subtraction is safe here.
            - Return `Some(result)`.
        - If `mode == 1`:
            - Contract specifies repaired behavior: return `None`. (Do not attempt to simulate C's UB).
        - Implicit else (should not happen due to pre-check): return `None`.

5.  **Output**:
    - Match the result of `uninit_partial_record`:
        - `Some(val)`: Print `val` using `println!("{}", val)`.
        - `None`: Print `"invalid"` using `println!("invalid")`.
    - Exit with code 0.

## Rust ownership and safety decisions

- **Pointers/Allocations**: No raw pointers or manual memory management required. The C `struct report` is replaced by a simple local variable inside the function or just direct calculation.
- **Initialization**: In C, `report.adjustment` was uninitialized for mode 1. In Rust, we avoid this entirely by returning `None` for mode 1, adhering to the contract's repair. No unsafe code is needed.
- **Parsing**: Use `String::parse()` which handles signs and bounds checking internally. Convert result to ranges manually as specified.
- **Types**:
    - `value`: `i32`.
    - `mode`: `u8`.
    - Return: `Option<i32>`.
- **Bounds Checking**: Explicit checks for `-99..=99` and `0..=1` are required because standard parsing allows wider ranges.
- **Arithmetic**: `value - 3` is safe from overflow for the input range. Use standard subtraction.

## Boundary cases and verification

**Representative Inputs:**

| Input (VALUE MODE) | Expected Stdout | Branch/Invariant Tested |
| :--- | :--- | :--- |
| `50 0` | `47` | Mode 0, normal computation |
| `-99 0` | `-102` | Mode 0, lower bound value |
| `99 0` | `96` | Mode 0, upper bound value |
| `50 1` | `invalid` | Mode 1 (repaired UB) |
| `0 0` | `-3` | Mode 0, zero value |
| `0 1` | `invalid` | Mode 1 with zero |
| `+10 0` | `7` | Leading plus sign parsing |
| `-10 0` | `-13` | Leading minus sign parsing |
| `100 0` | `invalid` | Value out of bounds (upper) |
| `-100 0` | `invalid` | Value out of bounds (lower) |
| `50 2` | `invalid` | Mode out of bounds |
| `50 -1` | `invalid` | Mode negative (parse error for u8? or just range check if parsed as i32 then cast? Contract says mode is `u8`. `"-1".parse::<u8>()` fails.) |
| `abc 0` | `invalid` | Non-numeric value |
| `50 abc` | `invalid` | Non-numeric mode |
| `50` (1 arg) | `invalid` | Incorrect argc |
| `50 0 extra` (4 args)| `invalid` | Incorrect argc |

**Verification Properties:**
- The harness must verify that `uninit_partial_record` returns `None` for all inputs where `mode != 0`.
- It must verify that for `mode == 0`, the result is exactly `value - 3`.
- It must verify that the main function prints `"invalid"` for any argument that fails parsing or range constraints.
- No stderr output should occur in any case.
