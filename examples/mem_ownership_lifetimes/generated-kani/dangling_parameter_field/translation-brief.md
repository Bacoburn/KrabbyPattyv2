## Rust interface

The standalone program must expose exactly one public function:

```rust
pub fn dangling_parameter_field(value: i32, mode: u8) -> Option<i32>
```

**Caller Responsibility (`main`):**
1.  Parse `argc == 3` from command-line arguments.
2.  Validate inputs are base-10 integers within specific bounds using `i64` intermediate storage to avoid parsing errors before range checks.
3.  Call `dangling_parameter_field(value, mode)`.
4.  Output the result: `Some(val)` prints `val`, `None` or invalid input prints `invalid`.
5.  Always exit with status code 0.

**Internal Mapping:**
*   **Parsing**: Handled in `main` via `std::env::args` and manual validation or `str::parse`. Must match `parse_arg` logic: rejects non-starting signs (other than +,-) or non-digits at start, ensures full consumption (`\0` at end of slice), and checks bounds [-99, 99] for value and [0, 1] for mode.
*   **Computation**: Implemented inside `dangling_parameter_field`.
*   **Synchronization/Concurrency**: None required. This is a pure functional translation of a single-threaded C program.
*   **Output**: `println!` to stdout. No stderr output ever.

## Observable behavior

**Input Consumption:**
*   Source: Command-line arguments via `std::env::args()`.
*   Expected Format: Exactly 3 tokens (`argv[0]`, `argv[1]`, `argv[2]`).
    *   `argv[1]`: Base-10 integer, optional leading `+` or `-`, no whitespace. Range: `[-99, 99]`.
    *   `argv[2]`: Base-10 integer, optional leading `+` or `-`, no whitespace. Range: `[0, 1]`.
*   Trailing data/arguments: If `argc != 3`, it is an invalid argument case.
*   Invalid characters in numeric fields: `None` (printed as "invalid").

**Output Rules:**
*   **Success Cases**:
    *   Input valid -> Computes result -> Prints result on its own line.
    *   Result is always defined as `value + 2`.
*   **Failure/Invalid Cases**:
    *   Wrong argument count (`argc != 3`).
    *   Parsing failure (non-digit, leading garbage).
    *   Range violation (`value < -99`, `value > 99`, `mode > 1`).
    *   Output: `invalid` on its own line.
*   **Exit Status**: Always `0`.
*   **Stderr**: Always empty.

**Specific C Contract Repair:**
*   In C, Mode 1 passes a struct by value to `adjusted_field`, which returns `&copy.adjusted`. This is a dangling pointer (UB).
*   The Rust contract specifies that Mode 1 should behave identically to Mode 0 regarding the *value* returned, despite the memory safety violation in C.
*   Therefore, `dangling_parameter_field` must return `Some(value + 2)` for both mode 0 and mode 1. It cannot actually "borrow" or "return a pointer" in the Rust sense because that would be UB or invalid memory access. It returns the scalar value.

## Step-by-step implementation

1.  **Main Entry Point**:
    *   Define `fn main()`.
    *   Get arguments using `std::env::args().collect::<Vec<String>>()`.
    *   Check if `args.len() != 3`. If true, print "invalid\n" and exit with code 0.

2.  **Parsing Helper**:
    *   Create a helper function or closure to parse a string argument into an `i64` within bounds `[min, max]`.
    *   Logic derived from C's `parse_arg`:
        *   Check first char: must be `+`, `-`, or `'0'..='9'`. If not, return error.
        *   Use `s.parse::<i64>()`. If it fails (overflow or invalid format within string context), check if it matches C's behavior. C uses `strtol`. Note: `strtol` allows leading whitespace? No, the check `*text != '+' && ...` prevents skipping whitespace. The prompt says "no whitespace". So strict parse.
        *   Check `end == text` (empty string) or non-null terminator. In Rust, if `parse()` succeeds, it consumed the whole integer. If there's trailing garbage like "123abc", `i64::from_str` fails. This matches C's `*end != '\0'`.
        *   Check range: `if val < min || val > max { return error }`.
        *   Cast to target type (`i32` or `u8`) only after validation.

3.  **Extract and Validate Args**:
    *   Parse `args[1]` with bounds `-99..=99` into `value: i32`.
    *   Parse `args[2]` with bounds `0..=1` into `mode: u8` (or `u32` then cast).
    *   If either parse fails, print "invalid\n" and exit 0.

4.  **Call Computation Function**:
    *   Call `let result = dangling_parameter_field(value, mode);`.

5.  **Compute Logic (`dangling_parameter_field`)**:
    *   Check ranges immediately? The contract says "Return None for any value or mode outside those ranges". However, `main` already validated these ranges before calling. To be safe and strictly follow the function contract, add explicit checks inside `dangling_parameter_field`:
        ```rust
        if !((-99..=99).contains(&value)) { return None; }
        if mode > 1 { return None; }
        ```
    *   **Mode Branching**:
        *   Although Mode 1 is UB in C, the Rust contract requires a "repaired" result.
        *   Compute `adjusted = value.checked_add(2)`.
        *   Since input is max 99, `99 + 2 = 101`, which fits in `i32`. No overflow risk for valid inputs.
        *   If Mode is 0: Return `Some(value + 2)`.
        *   If Mode is 1: Return `Some(value + 2)` (Repairs the UB by providing the defined semantic result).
    *   Note on "borrow a caller-owned packet": The prompt says "Return the scalar field by value, or borrow... for as long as the field view is needed." Since we are returning an `i32` (scalar field by value) and not a reference to the struct (which doesn't exist in Rust stack without leaking or aliasing issues that violate safety), we simply return the `i32`.

6.  **Output**:
    *   Match on `result`:
        *   `Some(val)` -> `println!("{}", val);`
        *   `None` -> `println!("invalid");`
    *   Exit implicitly with code 0.

## Rust ownership and safety decisions

**Pointers and Memory:**
*   C uses a struct `packet` passed by value to create a stack object, then takes its address. This creates a dangling pointer because the function returns and the stack frame is destroyed.
*   **Rust Decision**: Do not replicate the dangling pointer. Rust's borrow checker prevents returning references to local variables in `struct packet`. Instead, we compute the value directly. The "field pointer" concept is translated into returning the *value* of that field, as specified by the signature `-> Option<i32>`.

**Allocations and Borrows:**
*   No heap allocations needed for the core logic.
*   Strings from `std::env::args()` are owned by the process/Vec until dropped. We borrow string slices (`&str`) to parse them. These borrows live only as long as the `main` function scope, which is sufficient for parsing.

**Initialization and Drops:**
*   Struct initialization in C (`struct packet packet = {...}`) is irrelevant in Rust because we don't need the struct layout. We just use primitive arithmetic.
*   Resources are cleaned up automatically by RAII (drop handlers). No manual `free` needed.

**Type Conversions:**
*   `strtol` -> `str::parse::<i64>()`. Using `i64` prevents overflow during parsing if the input string represents a huge number, allowing us to check bounds afterwards safely.
*   Casting from `i64` to `i32` is safe because we verify `value < minimum || value > maximum` (where min/max fit in i32) before casting.

**Trait Imports:**
*   `std::env`: For arguments.
*   `std::process`: If manual exit code 0 is needed (though default is usually 0, it's good practice to be explicit if other exits were possible, but here it's always 0). Actually, just returning from main is fine.
*   Standard numeric traits are inherent.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0**: `value = 10, mode = 0`
    *   C Path: `compute(10, 0)` -> returns `packet.adjusted` (12).
    *   Rust Output: `12`.
    *   Exercises: Basic arithmetic, Mode 0 branch.

2.  **Valid Mode 1 (Repaired UB)**: `value = -50, mode = 1`
    *   C Path: `adjusted_field` returns dangling ptr -> UB.
    *   Rust Contract: Return `Some(-48)`.
    *   Rust Output: `-48`.
    *   Exercises: Mode 1 branch, signed arithmetic with negative numbers.

3.  **Lower Bound Value**: `value = -99, mode = 0`
    *   Computation: `-99 + 2 = -97`.
    *   Output: `-97`.
    *   Exercises: Lower bound parsing and math.

4.  **Upper Bound Value**: `value = 99, mode = 1`
    *   Computation: `99 + 2 = 101`.
    *   Output: `101`.
    *   Exercises: Upper bound parsing, no overflow (fits in i32).

5.  **Invalid Range (Value)**: `value = 100, mode = 0`
    *   Parsing fails or validation fails.
    *   Output: `invalid`.
    *   Exercises: Bounds check rejection.

6.  **Invalid Range (Mode)**: `value = 10, mode = 2`
    *   Parsing fails or validation fails.
    *   Output: `invalid`.
    *   Exercises: Mode bounds check rejection.

7.  **Argument Count**: `./prog 10 0 1` (argc=4)
    *   Output: `invalid`.
    *   Exercises: Argument count validation.

8.  **Empty Input Args**: `./prog "" "0"`
    *   Parsing fails (empty string not valid integer).
    *   Output: `invalid`.
    *   Exercises: String parsing edge case.

9.  **Leading Sign Validity**: `value = "+5", mode = "-1"`
    *   `+5` parses to 5 (Valid).
    *   `-1` fails range check `[0,1]`.
    *   Output: `invalid`.
    *   Exercises: Sign handling and secondary arg validation.

10. **Non-numeric Char**: `value = "abc", mode = "0"`
    *   Parsing fails.
    *   Output: `invalid`.
    *   Exercises: Non-digit rejection.

**Verification Properties:**
*   The function `dangling_parameter_field` must return `None` for any input outside the explicit contracts, even if `main` didn't check (defensive coding).
*   For inputs within bounds, both mode 0 and mode 1 must produce identical numerical results (`value + 2`).
*   No stderr output under any circumstances.
