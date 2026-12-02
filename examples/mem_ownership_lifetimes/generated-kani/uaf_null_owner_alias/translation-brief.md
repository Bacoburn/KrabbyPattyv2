## Rust interface

The public interface is a single function at the crate root. No structs or enums are required because the state is ephemeral and the input/output types are simple primitives.

```rust
pub fn uaf_null_owner_alias(value: i32, mode: u8) -> Option<i32>
```

**Callers and Responsibilities:**
*   **`main`**: Responsible for parsing command-line arguments (`ARGV[1]`, `ARGV[2]`) using `std::env::args()`. It maps parsed errors to the string `"invalid"` and computed results to their integer string representation, printing each with a newline.
*   **`uaf_null_owner_alias`**: Contains the business logic. It performs validation of its inputs (bounds checking) and computes the result. The contract specifies that `Kani` (the verifier) calls this helper directly. Therefore, all input validation regarding valid ranges must occur *inside* this function to ensure safe behavior for out-of-bounds verifier inputs.

## Observable behavior

**Input Consumption:**
*   **Source**: Command-line arguments via `std::env::args()`.
*   **Count**: Exactly 2 arguments expected after the program name (`argc == 3`). If fewer or more, it is an invalid argument case.
*   **Format**: Base-10 integers with optional leading sign (`+`/`-`). No whitespace allowed inside the number string. No trailing characters allowed (must parse to end of string).
*   **Limits**:
    *   `value`: Integer within `-99..=99`.
    *   `mode`: Integer within `0..=1`.

**Output and Exit Status:**
*   **Success (valid input, valid computation)**: Print the resulting integer followed by `\n`. Exit status `0`. Stderr is empty.
*   **Invalid Arguments**: If argument count is wrong or parsing fails (including out-of-bounds for value/mode), print `invalid\n`. Exit status `0`. Stderr is empty.
*   **Mode 1 Behavior**: The contract mandates returning `None` (rendered as `invalid`) for Mode 1 to repair the undefined behavior present in the C source. The output is `invalid\n`.

**Specific Failure Modes:**
1.  Wrong number of arguments.
2.  Non-integer characters in argument strings.
3.  Trailing non-null characters after the number.
4.  Value outside `-99..=99`.
5.  Mode outside `0..=1`.

## Step-by-step implementation

1.  **Implement `uaf_null_owner_alias`**:
    *   **Input Validation**: Check if `value < -99` or `value > 99`. If true, return `None`. Check if `mode != 0 && mode != 1`. If true, return `None`.
    *   **Mode Logic**:
        *   If `mode == 1`: Return `None` immediately. This repairs the UAF path.
        *   If `mode == 0`: Compute `result = value.checked_add(9)`.
            *   *Note*: Since `value` is guaranteed `-99..=99`, `value + 9` is within `-90..=108`, which fits in `i32`. Overflow is impossible here. Return `Some(result)`.

2.  **Implement `main`**:
    *   Retrieve args via `std::env::args()`.
    *   Check `args.len() != 3`. If true, print `"invalid\n"` and return `0`.
    *   Extract `arg_value = args[1]` and `arg_mode = args[2]`.
    *   Parse `value`:
        *   Attempt to parse `arg_value` as `i32` using `str::parse::<i32>()`.
        *   If parsing fails (InvalidFormat), print `"invalid\n"` and return `0`.
    *   Parse `mode`:
        *   Attempt to parse `arg_mode` as `u8` using `str::parse::<u8>()`.
        *   If parsing fails, print `"invalid\n"` and return `0`.
    *   Call `uaf_null_owner_alias(value, mode)`.
    *   Match on the result:
        *   `Some(res)`: Print `"{res}\n"`.
        *   `None`: Print `"invalid\n"`.
    *   Return `0`.

3.  **Refinement on Parsing**:
    *   The C code uses `strtol` with strict checks (`*end != '\0'`). Rust's `parse::<i32>()` already ensures the entire string is consumed and valid. It also handles signs correctly.
    *   However, the contract explicitly mentions the limits `-99..=99` and `0..=1`. The `parse` call for `u8` might succeed for values like `2`. Therefore, explicit range checks on the parsed integers are **required** before or after parsing to match the C behavior exactly.
    *   If `value` parses but is out of bounds, return `None` (handled in step 1 of helper).
    *   If `mode` parses to `2`, it is invalid per contract. Return `None`.

## Rust ownership and safety decisions

*   **Memory Management**: The C code uses `malloc`/`free`. Rust eliminates this need for the core logic because `i32` is a copy type. There are no heap allocations involved in the computation path.
*   **Null Pointer Alias Repair**: In C, Mode 1 frees `owner`, sets it to NULL, but accesses the old pointer via `cached`. This is Undefined Behavior (Use-After-Free). The contract explicitly requires repairing this by returning `None` for Mode 1. No actual "dangling pointer" simulation is needed or safe in Rust; we simply branch before any invalid access would conceptually occur.
*   **Signed Conversion**: `strtol` returns `long`. In Rust, `parse::<i32>()` handles the conversion directly. We must ensure that if `strtol` detects overflow in C (which it does via range checks against `-99..=99`), we mimic that rejection. Since `i32` parsing is done first, we apply the specific bounds `-99..=99` afterwards as per contract.
*   **Traits**: Import nothing special. Standard library primitives are sufficient.

## Boundary cases and verification

**Representative Inputs:**

| Input (`VALUE MODE`) | Expected Output | Reason/Branch Exercised |
| :--- | :--- | :--- |
| `10 0` | `19\n` | Mode 0, normal addition. |
| `-99 0` | `-90\n` | Mode 0, lower bound value. |
| `99 0` | `108\n` | Mode 0, upper bound value. |
| `50 1` | `invalid\n` | Mode 1 (repaired UAF path). |
| `-5 1` | `invalid\n` | Mode 1 with negative value. |
| `-99 0` | `-90\n` | Lower bound value check. |
| `99 0` | `108\n` | Upper bound value check. |
| `100 0` | `invalid\n` | Value out of bounds (`> 99`). |
| `-100 0` | `invalid\n` | Value out of bounds (`< -99`). |
| `50 2` | `invalid\n` | Mode out of bounds. |
| `50 -1` | `invalid\n` | Mode out of bounds. |
| `abc 0` | `invalid\n` | Parse error (non-integer). |
| `50 xyz` | `invalid\n` | Mode parse error. |
| `50 0 1` | `invalid\n` | Too many arguments. |
| `50` | `invalid\n` | Too few arguments. |
| `50 0\n` (with trailing whitespace in arg) | `invalid\n` | `parse::<i32>()` fails on whitespace if present in the string segment passed to it? No, `env::args()` strips nothing, but usually CLI args don't have internal whitespace unless quoted. If the user passes `"50 0"`, that is one arg. This case is covered by arg count. If the input is just `50 0` as two separate args, parsing succeeds. If the string has trailing chars like `50a`, `parse` fails. |
| `+50 1` | `invalid\n` | Sign handling in parse (valid C, valid Rust). Mode 1 still forces invalid. |

**Verification Properties:**
1.  **Helper Purity**: `uaf_null_owner_alias` must not panic or UB for any `i32`/`u8`. It returns `Option<i32>`.
2.  **Mode 1 Consistency**: Regardless of the value, Mode 1 always yields `None`. This aligns with the "repaired behavior" contract.
3.  **Bounds Strictness**: The range checks `-99..=99` and `0..=1` are inclusive. Inputs exactly at boundaries must be accepted (if mode is valid).
