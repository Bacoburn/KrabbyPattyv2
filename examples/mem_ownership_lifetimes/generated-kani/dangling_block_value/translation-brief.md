## Rust interface

The standalone Rust program must expose the following public signature at its root and call it from `main`:

```rust
pub fn dangling_block_value(value: i32, mode: u8) -> Option<i32>
```

**Callers and Responsibilities:**
1.  **`main`**: 
    *   Parses exactly two command-line arguments (`argv[1]`, `argv[2]`) as base-10 integers.
    *   Validates ranges: `value` in `[-99, 99]`, `mode` in `{0, 1}` (u8).
    *   Calls `dangling_block_value`.
    *   Prints the result: `"{result}\n"` for `Some`, `"invalid\n"` for `None`.
    *   Exits with status 0.
2.  **`dangling_block_value`**: 
    *   Implements the logic described in the contract. It is pure and stateless, returning `Option<i32>`.

**Structural Division:**
*   **Parsing/Validation**: Handled in `main` using `i32::from_str_radix` or manual parsing to enforce exact range constraints and argument count.
*   **Computation**: Encapsulated entirely within `dangling_block_value`.
*   **Synchronization**: None required (single-threaded).
*   **Output**: Handled in `main` via `std::io::stdout`.

## Observable behavior

**Input Consumption:**
*   **Source**: Command-line arguments (`argv[1]`, `argv[2]`).
*   **Count Constraint**: Exactly 3 arguments expected (`argc == 3`). If `argc != 3`, print `"invalid"` and exit 0.
*   **Format**: Base-10 integers, optional leading `+` or `-`, no whitespace, no trailing characters allowed (full string parse).
*   **Value Constraints**:
    *   `value`: `-99` to `99`.
    *   `mode`: `0` or `1` (as `u8`).
*   **EOF/Trailing Data**: The parsing function must reject strings that don't consume the entire input (e.g., `"123a"` is invalid).

**Output:**
*   **Success (valid inputs)**: Print the returned integer followed by a newline.
    *   Mode 0: Prints `value`.
    *   Mode 1: Prints `value - 2` (contractual repair, not C UB result).
*   **Failure (invalid inputs/args)**: Print `"invalid"` followed by a newline.
*   **Exit Status**: Always `0` for both success and failure cases.
*   **Stderr**: Empty in all paths.

**Repaired Behavior for Mode 1:**
*   C Source UB: Dangling pointer dereference.
*   Rust Contract: Return `value - 2`. This is the "repaired" result defined by the prompt.

## Step-by-step implementation

1.  **Define `dangling_block_value`**:
    *   **Input**: `value: i32`, `mode: u8`.
    *   **Validation**: 
        *   If `value < -99` or `value > 99`, return `None`.
        *   If `mode != 0 && mode != 1`, return `None`.
    *   **Logic (Mode 0)**: 
        *   Create a reference to `value` (simulating the "borrowed scratch value" concept, though in safe Rust, we just use the variable directly).
        *   Return `Some(value)`.
    *   **Logic (Mode 1 - Repaired)**:
        *   Compute `adjusted = value.checked_sub(2)`. Since range is small and we handle bounds above, this won't overflow for valid inputs in range. However, strictly follow contract: "input minus 2".
        *   If `value < -97`, `value - 2` would be `< -99`. But the contract says Mode 1 returns adjusted value. The prompt says "Use the result above for the repaired Rust mode." It does not explicitly say to clamp or return None for out-of-bound arithmetic results in mode 1, only that input validation returns None. 
        *   *Correction*: The contract says "Accept values from -99 through 99... Return None for any value or mode outside those ranges." It then says "Mode 1 returns the adjusted value...". It implies the adjustment happens on valid inputs. 
        *   Wait, does `value - 2` stay within `i32` limits? Yes, easily. Does it stay within `-99..=99`? Not necessarily (e.g., input `-99` -> result `-101`). The contract doesn't say to return `None` for arithmetic results outside the initial input range, only that *inputs* outside `-99..=99` are rejected. 
        *   So: Calculate `res = value - 2`. Return `Some(res)`.
    *   **Implementation Detail**: To strictly adhere to the "dangling stack pointer" narrative in a safe way, we can simulate the scope if desired, but logically it's just `Some(value - 2)`. The prompt asks for "safe, standalone Rust". We don't need actual UB simulation. We just implement the *contracted* behavior.

2.  **Implement `main`**:
    *   Get arguments via `std::env::args()`.
    *   Check length: if `.len() != 3`, print `"invalid\n"` and exit 0.
    *   Parse `argv[1]` as `i32`:
        *   Use `s.parse::<i32>()`. 
        *   Crucially, the C code uses `strtol` and checks `*end != '\0'`. Standard `parse()` in Rust also requires full consumption for string slices. However, we must verify it's exactly a valid integer.
        *   Check if result is `Ok(v)`. If Err, print `"invalid\n"`, exit 0.
        *   Check if `-99 <= v && v <= 99`. If not, print `"invalid\n"`, exit 0.
    *   Parse `argv[2]` as `u8` (or `i32` then cast):
        *   The C code parses as `int` with min 0 max 1.
        *   Check if result is `Ok(m)`. If Err, print `"invalid\n"`, exit 0.
        *   Check if `m == 0 || m == 1`. If not, print `"invalid\n"`, exit 0.
    *   Call `dangling_block_value(parsed_value, parsed_mode_u8)`.
    *   Match on Result:
        *   `Some(val)` -> `println!("{}", val);`
        *   `None` -> `println!("invalid");`
    *   Exit with code 0.

3.  **Refinement on Parsing (C parity)**:
    *   The C `parse_arg` explicitly checks `*text != '+' && *text != '-' && (*text < '0' || *text > '9')`. This means a string starting with nothing or invalid chars fails. `i32::from_str` handles signs.
    *   The C code rejects trailing data (`*end != '\0'`). `str.parse()` also requires full match.
    *   The C code checks `value < minimum || value > maximum`. We replicate this with explicit `if` checks after parsing.

## Rust ownership and safety decisions

**C Pointers/Allocations vs Rust Types:**
*   **C `const int *selected`**: In Rust, we do not manage raw pointers for the core logic because the UB is "repaired". We use stack-allocated variables (`i32`) directly.
*   **Scratch Variable (`int scratch`)**: In C, this goes out of scope. In Rust, if we were simulating the bug, we'd have to be careful. Since we are implementing the *repaired* contract, we simply compute `value - 2`. No dynamic allocation or raw pointers are needed for the logic itself.
*   **Ownership**: 
    *   Arguments passed to `dangling_block_value` are by value (Copy).
    *   Strings from `args()` are owned by the iterator initially but borrowed via `.nth(1)` etc. We convert them to `String` or parse directly from `&str`.

**Safe Rust Types & Methods:**
*   `std::env::args()`: Returns `Args` iterator (owned strings).
*   `str::parse::<T>()`: Parses string slices. 
*   `Option<i32>`: Represents the result, handling both valid computed values and input rejection logically within the function or caller. The contract forces validation in the function signature's implied domain, but the prompt says "Return None for any value or mode outside those ranges". This is a pre-condition check inside `dangling_block_value`.
*   `std::process::exit(0)`: Explicit exit.

**Signed Conversions & Bounds:**
*   Input `mode` is parsed as integer, validated to 0/1, then converted to `u8`.
*   Arithmetic `value - 2` uses wrapping-free subtraction. Since `i32` range is vast compared to `[-99, 99]`, no overflow occurs. No need for `wrapping_sub` or checked arithmetic specifically for bounds, but `checked_sub` could be used for pedantic safety against hypothetical wider inputs if validation wasn't first. Given validation happens *before* call, direct subtraction is safe.

## Boundary cases and verification

**Representative Inputs:**
1.  **Valid Mode 0**:
    *   Input: `"50 0"`
    *   Expected Output: `"50\n"`
    *   Branch: `mode == 0` in `dangling_block_value`.
2.  **Valid Mode 1 (Normal)**:
    *   Input: `"50 1"`
    *   Expected Output: `"48\n"` (50 - 2)
    *   Branch: `mode == 1` in `dangling_block_value`.
3.  **Valid Mode 1 (Edge Negative)**:
    *   Input: `"-99 1"`
    *   Expected Output: `"-101\n"` (-99 - 2)
    *   Branch: Mode 1 arithmetic result outside input range is allowed by contract.
4.  **Invalid Value (Too High)**:
    *   Input: `"100 0"`
    *   Expected Output: `"invalid\n"`
    *   Check: `value > 99`.
5.  **Invalid Value (Too Low)**:
    *   Input: `"-100 0"`
    *   Expected Output: `"invalid\n"`
    *   Check: `value < -99`.
6.  **Invalid Mode**:
    *   Input: `"50 2"`
    *   Expected Output: `"invalid\n"`
    *   Check: `mode != 0 && mode != 1`.
7.  **Missing Arguments**:
    *   Input: `"50"` (argc=2)
    *   Expected Output: `"invalid\n"`
    *   Check: `args.len() != 3`.
8.  **Non-numeric Input**:
    *   Input: `"abc 0"`
    *   Expected Output: `"invalid\n"`
    *   Check: Parse fails.
9.  **Trailing Characters**:
    *   Input: `"50x 0"`
    *   Expected Output: `"invalid\n"`
    *   Check: Parse fails (string doesn't convert entirely).

**Verification Properties:**
*   The function `dangling_block_value` must return `None` for all inputs outside `-99..=99` for value and `{0,1}` for mode.
*   All paths exit 0.
*   Stderr is empty.
