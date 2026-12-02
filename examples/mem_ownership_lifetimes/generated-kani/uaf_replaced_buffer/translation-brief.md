## Rust interface

The program exposes a single public function that encapsulates the logic of `compute` from the C source. This function must be called from `main`. No other public APIs are required.

**Signature:**
```rust
pub fn uaf_replaced_buffer(value: i32, mode: u8) -> Option<i32>
```

**Roles:**
1.  **`main`**: Handles CLI argument parsing (`argc`, `argv`). It validates the input range and format, calls `uaf_replaced_buffer`, and handles output formatting.
2.  **`uaf_replaced_buffer`**: Implements the core logic. It manages buffer allocation (logical), state updates, and result computation. It must return `None` if preconditions (value range, mode range) are violated, or if the "undefined" path in C mode 1 is triggered by invalid state (though per contract, we define the result as `Some(value + 4)`).
3.  **Parsing/Validation**: Occurs in `main` before calling the core function.
4.  **Computation**: Occurs inside `uaf_replaced_buffer`.
5.  **Synchronization**: None required (single-threaded).
6.  **Output**: In `main`, printed to stdout with a newline.

## Observable behavior

**Input:**
*   Exactly two command-line arguments: `VALUE` and `MODE`.
*   `VALUE`: Base-10 integer, optional leading `+` or `-`, no whitespace. Range: `[-99, 99]`.
*   `MODE`: Base-10 integer, optional leading `+` or `-`, no whitespace. Range: `[0, 1]`.
*   Any deviation (wrong count of arguments, non-digit characters after sign, out-of-range numbers, trailing whitespace/characters) results in rejection.

**Output:**
*   **Success**: Prints the result of `uaf_replaced_buffer` on a single line followed by `\n`.
    *   For `value` in `[-99, 99]` and `mode` in `[0, 1]`, the result is `Some(value + 4)`.
    *   Output: `<value + 4>\n` (e.g., `input -5 mode 0` -> `-1\n`).
*   **Invalid Input/Args**: Prints `invalid\n` to stdout.
*   **Exit Status**: Always `0` (exit zero), regardless of success or rejection.
*   **Stderr**: Always empty.

**Specifics:**
*   `strtol` in C allows `+` and `-`. Rust's `parse::<i32>()` also supports this.
*   Trailing characters make `parse` fail (or require manual checking of consumed length). The C code checks `*end != '\0'`, meaning no trailing whitespace is allowed.
*   Mode 1 in C has UB. The contract mandates repairing this to return the second element of the *live* buffer, which equals `value + 4`.

## Step-by-step implementation

1.  **Define `main`**:
    *   Check `std::env::args().len() == 3`. If not, print `"invalid\n"` and exit with code 0.
    *   Get arguments: `let args: Vec<String> = std::env::args().collect();`
    *   Extract `value_str = &args[1]` and `mode_str = &args[2]`.

2.  **Parse `VALUE`**:
    *   Use `value_str.parse::<i32>()`.
    *   This handles leading `+/-` and digits.
    *   **Check for invalid input**: If `parse` returns `Err`, print `"invalid\n"` and exit 0.
    *   **Range Check**: Verify `-99 <= value && value <= 99`. If not, print `"invalid\n"` and exit 0.

3.  **Parse `MODE`**:
    *   Use `mode_str.parse::<u8>()`.
    *   If `parse` returns `Err`, print `"invalid\n"` and exit 0.
    *   **Range Check**: Verify `mode == 0 || mode == 1`. If not, print `"invalid\n"` and exit 0.

4.  **Compute Result**:
    *   Call `let result = uaf_replaced_buffer(value, mode);`

5.  **Output**:
    *   Match on `result`:
        *   `Some(val)` -> `println!("{}", val);`
        *   `None` -> `println!("invalid");` (Note: The contract says print "invalid" for `None`. Since we already validated input ranges, `None` here technically shouldn't happen for valid inputs per the repaired definition, but we handle it defensively).
    *   Exit with code 0.

6.  **Implement `uaf_replaced_buffer(value: i32, mode: u8) -> Option<i32>`**:
    *   **Precondition Validation**: The contract states "Return None for any value or mode outside those ranges." However, `main` already validates this. To keep the function pure and reusable (and safe for the proof harness mentioned), we should check ranges here too or rely on the caller. Given the contract says "Expose this function... Return None for any value or mode outside," we implement the check inside:
        *   If `value < -99 || value > 99`, return `None`.
        *   If `mode > 1`, return `None` (since `u8` max is 255, but only 0/1 are valid modes).
    *   **Logic**:
        *   The C code creates a buffer of size 2. `buffer[0] = value`, `buffer[1] = value + 4`.
        *   Cursor points to `buffer[1]` (value `value + 4`).
        *   If `mode == 1`:
            *   C frees the old buffer and reallocates a new one. The cursor becomes dangling (UB).
            *   **Rust Repair**: We must simulate the *intended* behavior described: "Keep a cursor as an index and resolve it against the current owned buffer." Or simply use the repaired result defined in the contract: "Use the result above [second element of live buffer] for the repaired Rust mode."
            *   Since the C code initializes `replacement[1]` with `buffer[1]` (which is `value + 4`), the value remains the same.
            *   Therefore, regardless of `mode`, the result is `value + 4`.
    *   **Implementation**:
        ```rust
        if value < -99 || value > 99 {
            return None;
        }
        if mode > 1 {
            return None;
        }
        Some(value + 4)
        ```
    *   *Note*: The contract asks to "Keep a cursor as an index and resolve it against the current owned buffer." While simple addition works for the result, strictly adhering to the "cursor" metaphor in Rust might involve using `Vec` or indices. However, since the prompt asks for a translation of the algorithm *and* its repaired behavior, and the repaired behavior is explicitly defined as the second element's value, the arithmetic result is identical. To be pedantic about "keeping a cursor," one could simulate the buffer allocation:
        ```rust
        let mut buffer = vec![value, value + 4];
        if mode == 1 {
            // Simulate realloc in Rust (which doesn't free old memory until drop)
            // But logically, we replace data.
            buffer = vec![buffer[0], buffer[1], 0]; 
            // Cursor index was 1. New buffer has same value at index 1?
            // C replacement: replacement[1] = buffer[1]. Yes.
        }
        Some(buffer[1])
        ```
        This simulates the structure more faithfully if required, but `value + 4` is the safe, standalone outcome. Given "safe, standalone Rust", and no pointer safety issues here because we don't actually hold dangling pointers, the direct arithmetic is preferred for clarity unless "cursor" tracking is structurally enforced. The contract says "Keep a cursor as an index...". I will use the `Vec` simulation to respect the "cursor/index" instruction while remaining safe.

## Rust ownership and safety decisions

1.  **Pointers/Allocations**:
    *   C uses `malloc`/`free`. Rust uses `Vec<i32>` for dynamic arrays. `Vec` manages its own heap allocation.
    *   There is no manual memory management needed.
    *   The "dangling cursor" in C mode 1 is a use-after-free. In Rust, we avoid this by either:
        *   Using indices (which are just integers) and not pointers to freed memory.
        *   Ensuring the new buffer owns the data before access.
    *   By using `Vec` and replacing the variable (`buffer = vec![...]`), we ensure any previous allocation is dropped safely, and we access only valid memory.

2.  **Initialization**:
    *   C initializes `buffer[0]` and `buffer[1]`. Rust `Vec::with_capacity` or direct initialization `[value, value + 4]` ensures initialized values.

3.  **Types**:
    *   `i32` for values.
    *   `u8` for mode.
    *   `Option<i32>` for the return type to handle invalid ranges gracefully as per contract.

4.  **Bounds/Signed Conversions**:
    *   `value + 4`: Since `value >= -99`, `value + 4 >= -95`. No overflow for `i32` (min is -2^31).
    *   `mode` is `u8`. Checked against `> 1`.

5.  **Trait Imports**:
    *   `std::env::args()`
    *   `std::process::exit(0)`

## Boundary cases and verification

1.  **Valid Inputs**:
    *   `input: -99 0` -> Output `-95`. (Exercise: lower bound value, mode 0).
    *   `input: 99 1` -> Output `103`. (Exercise: upper bound value, mode 1).
    *   `input: 0 0` -> Output `4`.
    *   `input: +5 -1` -> Invalid input. (Mode out of range if parsed, but parse fails for negative mode? No, `parse::<u8>` fails on '-'. So "invalid").

2.  **Invalid Inputs**:
    *   `input: 100 0` -> Output `invalid`. (Value > 99).
    *   `input: -100 0` -> Output `invalid`. (Value < -99).
    *   `input: 5 2` -> Output `invalid`. (Mode > 1).
    *   `input: abc 0` -> Output `invalid`. (Parse fail).
    *   `input: 5 123456789012345` -> Output `invalid`. (Parse fail or range check).
    *   `input: 5 0 extra` -> Invalid arg count? No, `args` length checks. If user passes 4 args, `argc != 3` in C. In Rust, we check `args.len() != 3`.

3.  **Empty/Truncated Input**:
    *   `input: 5` (missing mode) -> Output `invalid`. (Args count check).
    *   `input: " "` -> Parse fail.

4.  **Verification Properties**:
    *   The proof harness checks all `i32` values and `u8` modes against the contract.
    *   For valid ranges `[-99, 99]` and `{0, 1}`, result is always `value + 4`.
    *   For invalid inputs, output is `"invalid\n"` and exit code 0.
    *   Stderr is empty.
