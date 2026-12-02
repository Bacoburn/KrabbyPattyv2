## Rust interface

The standalone program must expose and invoke the following function from `main`:

```rust
pub fn double_free_moved_job(value: i32, mode: u8) -> Option<i32>
```

**Call Hierarchy:**
1.  `main` parses command-line arguments (`std::env::args`).
2.  `main` validates the parsing results. If validation fails, it prints `invalid` and exits with status 0.
3.  If valid, `main` calls `double_free_moved_job(value, mode)`.
4.  `double_free_moved_job` performs computation:
    *   Checks ranges (`value` in `[-99, 99]`, `mode` in `{0, 1}`).
    *   If out of range, returns `None`.
    *   If in range, computes `value - 5`.
    *   In **Mode 0**: Simulates the defined behavior (transfer of ownership).
    *   In **Mode 1**: Returns the same computed result (`Some(value - 5)`), adhering to the contract's "repaired" behavior for undefined paths.
5.  `main` prints the result:
    *   If `Some(v)`, prints `{v}\n`.
    *   If `None`, prints `invalid\n`.

**Separation of Concerns:**
*   **Parsing**: Handled in `main` using standard library iterators and fallible conversion methods.
*   **Computation/Sync/Output**: Encapsulated in `double_free_moved_job`. Since the "double free" is eliminated by Rust's ownership model, no explicit synchronization or manual memory management is required in the safe translation. The "helper" concept maps to a local variable scope or a function call that consumes the value.

## Observable behavior

**Input Consumption:**
*   Source: Command-line arguments via `std::env::args()`.
*   Count: Exactly 3 tokens expected (`argv[0]`, `argv[1]`, `argv[2]`).
    *   If `argc != 3` (i.e., `args().count() != 3`), reject.
*   Format:
    *   Argument 1 (`VALUE`): Base-10 integer, optional leading `+` or `-`, digits `0-9`. Range check: `[-99, 99]`.
    *   Argument 2 (`MODE`): Base-10 integer, optional leading sign. Range check: `[0, 1]`.
    *   No whitespace inside the numbers. Trailing non-digit characters or extra tokens after the number cause rejection (matching `strtol`'s `*end != '\0'` logic).

**Output:**
*   **Success Path**: Prints the integer result (`value - 5`) followed by a newline to stdout.
*   **Invalid Input/Range Error**: Prints `invalid` followed by a newline to stdout.
*   **Stderr**: Always empty.
*   **Exit Status**: Always `0`, regardless of success or validation failure.

**Repaired Behavior for Mode 1:**
*   The C source exhibits undefined behavior in Mode 1 because it frees `job` twice (once in `finish`, once in `compute`).
*   The Rust contract mandates that Mode 1 **must return the result** (`value - 5`) just like Mode 0.
*   Therefore, the Rust implementation must **not** panic or fail for Mode 1; it must behave identically to Mode 0 regarding the output value.

## Step-by-step implementation

1.  **Entry Point (`main`)**:
    *   Import `std::env`.
    *   Retrieve args iterator: `let mut args = std::env::args();`.
    *   Skip binary name: `args.next();`.
    *   Extract value string and mode string:
        ```rust
        let val_str = args.next().ok_or(())?; // Return Err on missing arg
        let mode_str = args.next().ok_or(())?;
        ```
    *   Check for extra arguments: If `args.next()` is `Some(_)`, reject as invalid.

2.  **Parsing (`VALUE`)**:
    *   Convert `val_str` to `i32`.
    *   Strategy: Use `val_str.parse::<i32>().map_err(|_| ())`.
    *   Note: The C code uses `strtol` with manual digit/char checks. Rust's `parse` handles signs and digits but does not strictly enforce "no trailing whitespace" if parsed via standard library on strings that might contain internal spaces (though CLI args usually don't). To match C's strictness (`*end == '\0'`), ensure the parsed value consumes the whole string. `str::parse::<T>` generally matches this for integers unless there are weird unicode issues, but standard CLI args are ASCII.
    *   Validation: Check if `value` is in `[-99, 99]`. If not, map to invalid state.

3.  **Parsing (`MODE`)**:
    *   Convert `mode_str` to `u8` (or `i32` then cast).
    *   Strategy: `let mode_num = mode_str.parse::<u32>().map_err(|_| ())?;`.
    *   Validation: Check if `mode_num` is `0` or `1`. If not, map to invalid state.

4.  **Handling Invalid Parsing**:
    *   If any step above returns an error (parse failure, range check failure), print `"invalid\n"` and return `Ok(())` (exit 0).

5.  **Computation (`double_free_moved_job`)**:
    *   Define the function signature: `pub fn double_free_moved_job(value: i32, mode: u8) -> Option<i32>`.
    *   **Range Checks**:
        ```rust
        if value < -99 || value > 99 {
            return None;
        }
        if mode != 0 && mode != 1 {
            return None;
        }
        ```
    *   **Mode 0 (Defined)**:
        *   The C code allocates a `job`, sets `value`, calls `finish` (which computes and frees), then returns.
        *   In Rust, simulate ownership transfer to a "helper" scope that consumes the data.
        ```rust
        let result = compute_helper(value);
        Some(result)
        ```
    *   **Mode 1 (Undefined in C, Repaired in Rust)**:
        *   The contract specifies using the same result logic. We do not simulate the double free (which would be UB or panic). We simply return the computed value.
        ```rust
        let result = compute_helper(value);
        Some(result)
        ```
    *   **Helper Function (`compute_helper`)**:
        *   Takes `i32` by value (ownership moves in).
        *   Computes `value - 5`.
        *   Returns `i32`.
        *   *Note*: No heap allocation is needed for this simple arithmetic. The "job" struct in C was just a carrier for the value. Rust passes primitives by value automatically, satisfying the "move to helper" requirement implicitly and safely.

6.  **Output Formatting**:
    *   Call `double_free_moved_job(value, mode)`.
    *   Use `.unwrap_or(-999)`? No, handle `Option`:
        ```rust
        match double_free_moved_job(value, mode) {
            Some(res) => println!("{}", res),
            None => println!("invalid"),
        }
        ```
    *   Since invalid inputs are handled in step 4, `None` here only comes from out-of-bounds *values* passed to the function if we hadn't filtered them earlier. However, step 4 filters them *before* calling. To strictly follow the contract's flow where `double_free_moved_job` returns `None` for bad ranges, we can call it directly:
        ```rust
        let result = double_free_moved_job(value, mode);
        match result {
            Some(v) => println!("{}", v),
            None => println!("invalid"),
        }
        ```

## Rust ownership and safety decisions

**Pointers and Allocations:**
*   C uses `malloc`/`free` for `struct job`.
*   Rust has no manual pointers here. The "job" is effectively the `i32` value itself.
*   **Ownership Move**: The contract states "Move an owned job to the helper." In Rust, passing `value: i32` to a function moves ownership of the integer (stack-allocated) implicitly. This satisfies the semantic intent without unsafe code.

**Initialization and Borrowing:**
*   No raw pointers or borrows are used.
*   The `Option<i32>` return type represents the potential absence of a result (due to invalid input ranges in the contract definition), although in this specific program logic, we map parsing errors and range errors to printing `"invalid"`.

**Signed Conversions and Bounds:**
*   Input strings are parsed into `i32` and `u8`/`u32`.
*   Range checks (`-99..=99` and `0..=1`) are explicit integer comparisons.
*   Arithmetic `value - 5` is performed on `i32`. Since input is bounded by `[-99, 99]`, the result is bounded by `[-104, 94]`, which fits safely in `i32`. No wrapping or overflow concerns.

**Safe Rust Types:**
*   `String` (from `args.next()`)
*   `i32`, `u8` (primitives)
*   `Option<i32>` (return type)
*   `io::Result<()>` or `()` for main exit handling.

**Trait Imports:**
*   `std::str::FromStr` is implicitly used by `parse::<T>()`.
*   `std::env::args()`.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0**: `50 0`
    *   Parse: `value=50`, `mode=0`.
    *   Compute: `50 - 5 = 45`.
    *   Output: `45\n`.
    *   Branch: Range check pass -> Mode 0 path -> Helper return.

2.  **Valid Mode 1 (Repaired)**: `50 1`
    *   Parse: `value=50`, `mode=1`.
    *   Compute: `50 - 5 = 45`.
    *   Output: `45\n`.
    *   Branch: Range check pass -> Mode 1 path -> Helper return (Same as Mode 0).

3.  **Negative Bounds**: `-99 0`
    *   Compute: `-99 - 5 = -104`.
    *   Output: `-104\n`.

4.  **Upper Bounds**: `99 1`
    *   Compute: `99 - 5 = 94`.
    *   Output: `94\n`.

5.  **Out of Range Value (Low)**: `-100 0`
    *   Contract says return `None` for value outside `[-99, 99]`.
    *   Output: `invalid\n`.

6.  **Out of Range Value (High)**: `100 0`
    *   Output: `invalid\n`.

7.  **Invalid Mode**: `50 2`
    *   Contract says return `None` for mode outside `{0, 1}`.
    *   Output: `invalid\n`.

8.  **Missing Arguments**: `50`
    *   `argc != 3`.
    *   Output: `invalid\n`.

9.  **Non-numeric Input**: `abc 0`
    *   Parse fails.
    *   Output: `invalid\n`.

10. **Trailing Garbage in Value**: `50x 0`
    *   C's `strtol` checks `*end != '\0'`. Rust's `parse::<i32>()` typically rejects strings with trailing non-digit characters (unless using specific parsers that ignore them, but standard `str::parse` is strict for integers).
    *   Output: `invalid\n`.

11. **Leading Sign**: `-50 0`
    *   Valid negative input.
    *   Output: `-55\n`.

**Verification Properties:**
*   **Identity**: For all valid `value` and `mode \in {0,1}`, output is `value - 5`.
*   **Exhaustion**: The proof contract mentions checking against all `i32` values. The implementation must correctly return `None` (leading to "invalid" print) for any `value < -99` or `value > 99`, and any `mode \notin {0,1}`.
*   **Safety**: Ensure no panics occur during parsing of large numbers (handled by `parse` returning `Err`) or invalid UTF-8 in args (unlikely in standard test harnesses, but `args()` yields `String`).
