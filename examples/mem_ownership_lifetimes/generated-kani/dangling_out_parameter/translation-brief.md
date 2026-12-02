## Rust interface

- **Public API**:
  - `pub fn dangling_out_parameter(value: i32, mode: u8) -> Option<i32>`
    - Accepts `value` in `[-99, 99]`.
    - Accepts `mode` in `[0, 1]`.
    - Returns `None` if inputs are out of range.
    - Returns `Some(sum)` where `sum = value + (value + 1)`.
- **Callers**:
  - `main` must parse command-line arguments and call `dangling_out_parameter`.
  - No other public functions are required.
- **Responsibility Breakdown**:
  - **Parsing**: Handled in `main` using standard library argument parsing.
  - **Computation**: Handled inside `dangling_out_parameter`.
  - **Synchronization**: Not applicable (single-threaded, no shared state).
  - **Output**: Handled in `main` via `println!`.

## Observable behavior

- **Input Consumption**:
  - Reads exactly two command-line arguments from `std::env::args()`.
  - Argument 1: `VALUE` (base-10 integer, optional leading sign `[+-]?`, no whitespace).
  - Argument 2: `MODE` (base-10 integer, optional leading sign `[+-]?`, no whitespace).
  - **Delimiters**: None required between args; they are separated by OS argv boundaries.
  - **EOF/Trailing Data**: `std::env::args()` handles termination. Trailing arguments beyond index 2 are ignored if count is exactly 3, or rejected if count != 3.
  - **Defaults**: No defaults. Missing args result in rejection.

- **Output and Exit Status**:
  - **Success Path (Valid inputs)**:
    - Prints the computed integer sum on its own line to `stdout`.
    - Exits with status code `0`.
    - Empty `stderr`.
  - **Rejection Path (Invalid args or out-of-range values)**:
    - Prints `invalid` on its own line to `stdout`.
    - Exits with status code `0`.
    - Empty `stderr`.

- **Edge Cases in Contract**:
  - C Mode 1 had undefined behavior due to dangling pointer. The Rust contract specifies that the "repaired result" (the correct sum) must be returned for Mode 1.

## Step-by-step implementation

1. **Setup Main Entry Point**:
   - Implement `fn main()`.
   - Access command-line arguments via `std::env::args().collect::<Vec<String>>()`.
   - Check vector length. If not exactly 3, print `invalid` and exit(0).

2. **Parse Arguments**:
   - Take `argv[1]` as string `arg_value` and `argv[2]` as string `arg_mode`.
   - Implement a helper function `parse_i32_clamped(text: &str, min: i32, max: i32) -> Option<i32>`.
     - Check if `text` matches regex `/^[-+]?[0-9]+$/` or manually iterate chars to ensure valid digits/signs.
       - *Note*: The C code uses `strtol` which allows leading whitespace (though contract says no whitespace, we follow C's robustness or strictness? Contract says "no whitespace". We will strictly enforce no whitespace in parsing to match "optional leading sign and no whitespace").
     - Parse into `i64` first to avoid immediate overflow, then check range `[min, max]`.
     - If out of range or invalid format, return `None`.
   - Call `parse_i32_clamped(&arg_value, -99, 99)`. If `None`, print `invalid`, exit(0). Let result be `value: i32`.
   - Call `parse_i32_clamped(&arg_mode, 0, 1)`. If `None`, print `invalid`, exit(0). Let result be `mode_raw: i32`.
   - Cast `mode_raw` to `u8`.

3. **Invoke Domain Logic**:
   - Call `let result = dangling_out_parameter(value, mode);`.

4. **Compute Result Inside `dangling_out_parameter`**:
   - **Validation**:
     - If `value < -99` or `value > 99`, return `None`.
     - If `mode != 0` and `mode != 1`, return `None`. (Actually, the `u8` type prevents invalid bits other than 0/1 if we assume strict input validation in main, but the function should technically check or rely on caller. Given the signature `u8`, it could be 2+. The contract says "Accept values... and modes 0 and 1". We should return `None` for mode != 0 && mode != 1).
   - **Computation**:
     - Define a local array: `let items = [value, value + 1];` (Safe stack allocation, no dangling pointer).
     - Calculate sum: `let sum: i32 = items[0].wrapping_add(items[1]);`.
       - *Note*: Since values are small (-99 to 99), overflow is impossible with standard addition (`value + value + 1` max is 199, min is -197). `wrapping_add` is safe but `+` is sufficient. We will use `+` for clarity as overflow is not possible here.
     - Return `Some(sum)`.

5. **Output Handling in Main**:
   - Match on `result`:
     - `Some(v)` -> `println!("{}", v)`.
     - `None` -> `println!("invalid")`.
   - `std::process::exit(0)`.

## Rust ownership and safety decisions

- **Pointer Safety & Dangling References**:
  - The C code's bug was storing a pointer to `scratch` (local stack array) in `struct view`.
  - In Rust, we avoid this entirely by creating the array `[value, value + 1]` on the stack inside the function and summing it directly before it goes out of scope.
  - We do **not** return a reference to the local array. We return the computed `i32`. This eliminates the "dangling output parameter" issue.

- **Allocations**:
  - No heap allocations are necessary. The array is small enough for the stack.
  - If one wished to simulate the "array" structure, `Vec<i32>` could be used, but `i32` return is simpler and satisfies the contract.

- **Parsing and Conversion**:
  - Use `str::parse::<i64>()` for robust parsing.
  - Check bounds explicitly after parsing to prevent truncation issues if `i64` range were larger than `i32` range (though here min/max are within `i32`).
  - Ensure no leading/trailing whitespace is accepted by validating the string content before parsing or checking that the parsed string matches the original exactly. The C `strtol` skips leading whitespace. To match "no whitespace" in contract description strictly: check `arg.trim().len() == arg.len()` first, or just rely on `parse` behavior if we want to be permissive. The contract says "optional leading sign and no whitespace". We will strictly reject inputs with internal whitespace (e.g., "1 2") which `strtol` might parse partially, but standard `i32::from_str` requires exact match.

- **Traits**:
  - Standard `i32` arithmetic.
  - `std::env::args`.
  - `std::process::exit`.

## Boundary cases and verification

- **Input: `-99 0`**
  - Array: `[-99, -98]`. Sum: `-197`.
  - Output: `-197`.
  - Exercises: Min value, Mode 0.

- **Input: `99 1`**
  - Array: `[99, 100]`. Sum: `199`.
  - Output: `199`.
  - Exercises: Max value, Mode 1 (the previously unsafe path). Verifies repaired behavior.

- **Input: `50 2`**
  - Mode 2 is invalid.
  - Output: `invalid`.
  - Exercises: Invalid mode rejection.

- **Input: `100 0`**
  - Value out of range.
  - Output: `invalid`.
  - Exercises: Value limit rejection.

- **Input: `-100 0`**
  - Value out of range.
  - Output: `invalid`.

- **Input: `5` (missing arg)**
  - Output: `invalid`.
  - Exercises: Argument count check.

- **Input: `abc def`**
  - Parse failure.
  - Output: `invalid`.

- **Verification Properties**:
  - For all valid `value` in `[-99, 99]` and `mode` in `[0, 1]`, the output is `value * 2 + 1`.
  - The program exits with code 0 for all paths (both success and error).
