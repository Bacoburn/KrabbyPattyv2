## Rust interface

The program exposes a single public function that encapsulates the core logic. The `main` function handles argument parsing, calls this function, and formats output.

**Public API:**
```rust
pub fn double_free_error_path(value: i32, mode: u8) -> Option<i32>
```

**Call Sites:**
1.  **`main`**: Parses `argv[1]` as `value` and `argv[2]` as `mode`. Calls `double_free_error_path`.
2.  **Output**: Prints the result of `Option::map` applied to `ToString::to_string` for `Some`, or the string `"invalid"` for `None` (including parsing errors).

**Responsibility Breakdown:**
*   **Parsing**: Performed in `main` using `str::parse`. No external crates allowed.
*   **Computation/Logic**: Encapsulated in `double_free_error_path`. This function must simulate the "report" lifecycle without actual memory management issues, ensuring deterministic behavior regardless of the C source's UB.
*   **Synchronization**: None required. The program is single-threaded.
*   **Output**: Performed in `main` via `std::io::stdout`.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   If `argc != 3`, output `"invalid"` to stdout, exit code `0`.
*   **`value` (arg 1)**:
    *   Must be a valid base-10 signed integer.
    *   Allowed range: `-99` to `99` inclusive.
    *   Parsing rules match C's `parse_arg`: leading `+` or `-` is allowed, but no whitespace within the string, and the entire string must be consumed (no trailing chars).
    *   If parsing fails or value is out of bounds, output `"invalid"`, exit code `0`.
*   **`mode` (arg 2)**:
    *   Must be a valid base-10 unsigned integer.
    *   Allowed range: `0` to `1` inclusive.
    *   Same parsing strictness as `value`.
    *   If parsing fails or value is out of bounds, output `"invalid"`, exit code `0`.

**Computation Logic (`double_free_error_path`):**
*   **Mode 0**: Returns `Some(value + 6)`.
    *   In the C source, this involves allocating a `report` struct, setting `total = value + 6`, and freeing it once in the `cleanup` label.
    *   In Rust, this is a pure arithmetic operation returning an `Option`. The "ownership" of the conceptual report is held by the `Some` variant's lifetime or simply discarded after computation.
*   **Mode 1**: Returns `None`.
    *   In C, mode 1 triggers `free(report)` followed by a jump to `cleanup:` which calls `free(report)` again (Double Free UB).
    *   **Repaired Behavior**: The contract explicitly states to use the result `None` for this path. This simulates a "failed operation" where no valid report is returned, effectively avoiding the double-free by not returning the intermediate value.

**Output Format:**
*   Success (`Some(i32)`): Print the integer followed by `\n`.
*   Failure (`None` or parse error): Print `invalid` followed by `\n`.
*   **Exit Status**: All paths (valid input, invalid input) exit with code `0`.
*   **Stderr**: Empty for all paths.

## Step-by-step implementation

1.  **Main Function Setup**:
    *   Import `std::env; std::process; std::str::FromStr; std::convert::TryFrom`.
    *   Access command-line arguments via `std::env::args().collect::<Vec<String>>()`.
    *   Check length: If `len() != 3`, print `"invalid\n"` and return/exit.

2.  **Parse `value`**:
    *   Retrieve `argv[1]` (index 1).
    *   Use `i32::from_str(&s)` to parse.
    *   If `Err(_)`, print `"invalid\n"` and exit.
    *   Validate range: Check if parsed `value` is within `[-99, 99]`.
        *   If `value < -99 || value > 99`, print `"invalid\n"` and exit.

3.  **Parse `mode`**:
    *   Retrieve `argv[2]` (index 2).
    *   Use `u8::from_str(&s)` to parse.
    *   If `Err(_)`, print `"invalid\n"` and exit.
    *   Validate range: Check if parsed `mode` is within `[0, 1]`.
        *   If `mode > 1`, print `"invalid\n"` and exit.

4.  **Execute Logic**:
    *   Call `let result = double_free_error_path(value, mode);`.

5.  **Format Output**:
    *   Match on `result`:
        *   `Some(val)` -> `println!("{}", val);`
        *   `None` -> `println!("invalid");`

6.  **Exit**:
    *   Return from `main` (standard exit code 0).

**Implementation of `double_free_error_path`**:
1.  Input: `value: i32`, `mode: u8`.
2.  Check `mode`:
    *   If `mode == 0`:
        *   Compute `res = value.checked_add(6)`.
        *   Note: Since input is constrained to `[-99, 99]`, `value + 6` will be in `[-93, 105]`. This fits safely within `i32`. However, using `checked_add` is safer practice. If it were to fail (impossible here given constraints), return `None`.
        *   Return `Some(res)`.
    *   If `mode == 1`:
        *   The contract defines this as a "failed operation" returning `None`.
        *   Return `None`.
    *   Any other mode (should be prevented by caller, but good for defense-in-depth):
        *   Return `None`.

**Note on "Cleanup"**:
The prompt asks to "Keep one owning report variable and use `Option` for the result."
In the Mode 0 path:
*   Conceptually, the "report" is the computed value.
*   We create a temporary holding structure if necessary, but since we return `Some(i32)`, the "ownership" moves directly to the caller.
*   There is no explicit resource cleanup needed in safe Rust because integers are `Copy`. The constraint "Release a report on the error path... again during common cleanup" is satisfied by the fact that Mode 1 returns `None` (no report released/returned) and Mode 0 returns `Some` (report value delivered, then dropped when out of scope). The double-free UB is avoided by not modeling the free() calls in safe Rust.

## Rust ownership and safety decisions

**C Pointers and Allocations vs. Rust:**
*   **C `struct report *`**: Represented conceptually by the `Option<i32>` return type.
    *   In Mode 0: The "report" content (`value + 6`) is transferred via `Some`. The C code frees it in `cleanup`. In Rust, the `i32` inside `Some` is `Copy`, so no drop side-effects occur. The "allocation" is stack-based conceptually.
    *   In Mode 1: The C code attempts to free a pointer then jump to cleanup to free it again. The contract mandates returning `None`. This means the "report" is effectively leaked or discarded in the conceptual model, but safely represented as non-existent (`None`) in Rust.
*   **`malloc`/`free`**: Replaced by stack allocation (implicit) and `Option` semantics. No explicit heap allocation is needed for this simple integer transformation. If strict adherence to "one owning report variable" requires a struct, one could define:
    ```rust
    struct Report { total: i32 }
    ```
    But since we only output the total, `i32` is sufficient. The prompt says "Keep one owning report variable...". To be strictly compliant with the *structure* of the logic while remaining safe:
    
    *Decision*: Use `Option<i32>` directly as the result of the computation. The "report" is the successful computation outcome.

**Ownership Movement:**
1.  `value` and `mode` are passed by value into `double_free_error_path`.
2.  If Mode 0, a new `i32` is created (owned by the function) and moved into `Some`, then returned to `main`.
3.  If Mode 1, no new resource is created. `None` is returned.

**Initialization Rules:**
*   Rust requires all paths to initialize variables or return early. The pattern matching on `mode` ensures this.

**Bounds and Conversions:**
*   Input parsing uses standard library `FromStr`.
*   Range checks are explicit integer comparisons.
*   No signed-to-unsigned conversion issues because `value` stays `i32` until printing.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0 (Normal)**:
    *   Input: `42 0`
    *   Expected: `48` (42 + 6)
    *   Branch: `mode == 0`, success path.
    
2.  **Valid Mode 0 (Edge Low)**:
    *   Input: `-99 0`
    *   Expected: `-93` (-99 + 6)
    *   Branch: `mode == 0`, lower bound value.

3.  **Valid Mode 0 (Edge High)**:
    *   Input: `99 0`
    *   Expected: `105` (99 + 6)
    *   Branch: `mode == 0`, upper bound value.

4.  **Valid Mode 1 (Repaired UB)**:
    *   Input: `50 1`
    *   Expected: `invalid`
    *   Branch: `mode == 1`, returns `None`.

5.  **Mode Boundary (Invalid Mode)**:
    *   Input: `50 2`
    *   Expected: `invalid`
    *   Reason: `mode > 1` fails validation in `main`.

6.  **Value Boundary (Invalid Value Low)**:
    *   Input: `-100 0`
    *   Expected: `invalid`
    *   Reason: `value < -99` fails validation in `main`.

7.  **Value Boundary (Invalid Value High)**:
    *   Input: `100 0`
    *   Expected: `invalid`
    *   Reason: `value > 99` fails validation in `main`.

8.  **Parsing Edge Cases**:
    *   Input: `+42 0` -> Valid? C `parse_arg` allows leading `+`. Rust `i32::from_str` also allows `+`. So this should output `48`.
    *   Input: `50 01` -> Invalid? Rust `u8::from_str("01")` parses as `1`. Valid. Output `invalid` (because mode 1).
    *   Input: `50 0x1` -> Invalid. Rust `u8::from_str` fails on hex prefix for base 10 string unless specified. Default is strict decimal. So "invalid".
    *   Input: `50 1 ` (trailing space) -> Invalid. `FromStr` fails.

9.  **Argument Count**:
    *   Input: `42 0 extra` -> Invalid (argc != 3 check in main logic, or vector length check). Output `invalid`.
    *   Input: `42` -> Invalid. Output `invalid`.

10. **Empty String / No Args**:
    *   Input: (empty program call) -> Invalid. Output `invalid`.

**Verification Properties:**
*   The output for Mode 0 is strictly `value + 6`.
*   The output for Mode 1 is strictly `invalid` (simulating the "failure" of the UB path).
*   No stderr output in any case.
*   Exit code 0 in all cases.
