## Rust interface

**Public API:**
```rust
pub fn uaf_closed_session(value: i32, mode: u8) -> Option<i32>
```

**Callers:**
- `main` must call `uaf_closed_session`.
- **Parsing/Validation**: Belongs in `main` (or a private helper called by `main`). It parses `argv[1]` and `argv[2]`.
- **Computation**: Belongs inside `uaf_closed_session`.
- **Synchronization**: Not required. The "session" is a local value/closure, not a shared resource.
- **Output**: Belongs in `main`. Prints the result or "invalid".

**Private Helpers (suggested):**
- `parse_int(text: &str, min: i32, max: i32) -> Option<i32>`

## Observable behavior

**Input:**
- Expects exactly 2 command-line arguments (`argv[1]`, `argv[2]`).
- `argc` must be 3. If `argc != 3`, output `invalid`.
- Each argument is a base-10 integer with optional leading `+` or `-`.
- No whitespace allowed within the number string (implied by `strtol` behavior in C and typical CLI parsing expectations for this specific contract style, though strictly `strtol` stops at non-digits; however, `parse_arg` checks `*end != '\0'`, requiring strict match).

**Validation Logic:**
1. Check `argc == 3`.
2. Parse `argv[1]` into `value` with range `[-99, 99]`.
3. Parse `argv[2]` into `mode` with range `[0, 1]`.
4. If any parsing fails or values are out of bounds, output `invalid`.

**Computation Logic (`uaf_closed_session`):**
- If `value` is not in `[-99, 99]` OR `mode` is not `0` or `1`: Return `None` immediately.
- **Mode 0**:
    - Compute `result = 2 * value + 1`.
    - Return `Some(result)`.
- **Mode 1**:
    - In C, this triggers UAF. In Rust, we model the *repaired* behavior defined in the contract: "Returns `None`".
    - Return `None`.

**Output:**
- If arguments are invalid or computation yields `None`: Print `invalid\n`.
- If computation yields `Some(n)`: Print `n\n`.
- Exit code: `0` for all paths (valid input processed, even if result is "invalid" result of computation). The contract says "All these paths exit zero". Note: In C, `argc != 3` prints "invalid" and exits 0.

**Stderr:**
- Empty for all valid execution paths.

## Step-by-step implementation

1.  **Main Setup**: Create a standard Rust binary entry point (`fn main()`).
2.  **Argument Parsing**:
    - Access `std::env::args().collect::<Vec<String>>()`.
    - Check length is exactly 3. If not, print "invalid" and return/exit 0.
    - Extract `argv1` and `argv2`.
3.  **Helper `parse_int`**:
    - Input: `text: &str`, `min: i32`, `max: i32`.
    - Check if `text` is empty. If so, return `None`.
    - Use `i32::from_str_radix(text, 10)` or manual parsing to handle signs and digits.
    - Crucially, ensure the entire string was consumed (no trailing characters).
    - Check range `[min, max]`.
    - Return `Some(i)` or `None`.
4.  **Validate Inputs in `main`**:
    - Call `parse_int(argv1, -99, 99)`. If `None`, print "invalid", exit 0.
    - Call `parse_int(argv2, 0, 1)`. If `None`, print "invalid", exit 0.
    - Cast the mode result to `u8`.
5.  **Invoke `uaf_closed_session`**:
    - Pass validated `value` and `mode`.
6.  **Implement `uaf_closed_session`**:
    - **Guard Clause**: If `value < -99` or `value > 99` or `mode > 1`, return `None`. (Note: Parsing in main handles this, but contract says "Accept values... Return None for any value... outside those ranges", so explicit check inside is safe and redundant if main does it strictly, but good practice).
    - **Branch Mode 0**:
        - Calculate `res = value * 2 + 1`. (Use checked arithmetic or saturating if concerned about overflow, but `-99*2+1` fits in `i32`).
        - Return `Some(res)`.
    - **Branch Mode 1**:
        - Contract specifies repaired behavior: "Mode 1 closes the session and returns `None`".
        - Do not attempt to call a callback on freed memory.
        - Return `None`.
7.  **Output Result in `main`**:
    - Match the result of `uaf_closed_session`.
    - `Some(n)` -> `println!("{}", n)`.
    - `None` -> `println!("invalid")`.
8.  **Exit**: Return from main (exit code 0).

## Rust ownership and safety decisions

**Pointer/Allocation Mapping:**
- C uses `malloc` for `struct session`. Rust uses stack allocation or owned closures.
- **Session Context**: In Mode 0, the "context" is just the integer `value`. We don't need a heap-allocated struct. We can pass `value` directly to the computation logic.
- **Callback**: The C code passes a pointer to a session struct to a callback. In Rust, we model this as a closure or direct calculation since the state is trivial (`reading`).
    - *Approach A (Closure)*: Define a closure `|s: i32| -> i32 { 2*s + 1 }`. Pass `value` to it. This mimics passing context.
    - *Approach B (Direct)*: Since the contract asks to model "open session with owned value", we can use an `Option<i32>` as the session state.
        - Initialize: `let mut session = Some(value);`
        - Callback logic: `match session { Some(v) => 2*v + 1, None => unreachable!() }`
        - Close (Mode 1): `session = None;`
- **Safety**: By using `Option<i32>` and dropping it (or setting to None) before any attempt to use it as a callback context, we prevent the UAF. The contract explicitly defines the repaired behavior for Mode 1 as returning `None`, so we simply don't perform the computation or return the result.

**Types:**
- `value`: `i32`
- `mode`: `u8`
- Return: `Option<i32>`

**Bounds/Conversions:**
- Ensure `parse_int` handles the sign character correctly. Rust's `i32::from_str` handles `+` and `-`.
- Check for exact string match to avoid partial parses (e.g., "10abc" should fail).

## Boundary cases and verification

**Test Inputs & Expected Results:**

1.  **Valid Mode 0, Positive**:
    - Input: `10 0`
    - Calc: `2*10 + 1 = 21`
    - Output: `21`

2.  **Valid Mode 0, Negative**:
    - Input: `-5 0`
    - Calc: `2*(-5) + 1 = -9`
    - Output: `-9`

3.  **Valid Mode 0, Zero**:
    - Input: `0 0`
    - Calc: `1`
    - Output: `1`

4.  **Boundary Value Min (Mode 0)**:
    - Input: `-99 0`
    - Calc: `-197`
    - Output: `-197`

5.  **Boundary Value Max (Mode 0)**:
    - Input: `99 0`
    - Calc: `199`
    - Output: `199`

6.  **Valid Mode 1 (Repaired UAF)**:
    - Input: `5 1`
    - Behavior: Session "closed", returns None.
    - Output: `invalid`

7.  **Invalid Argument Count**:
    - Input: `5` (argc=2)
    - Output: `invalid`

8.  **Value Out of Range**:
    - Input: `100 0`
    - Parse fails range check.
    - Output: `invalid`

9.  **Mode Out of Range**:
    - Input: `5 2`
    - Parse fails range check.
    - Output: `invalid`

10. **Non-Integer Input**:
    - Input: `abc 0`
    - Parse fails.
    - Output: `invalid`

11. **Trailing Characters**:
    - Input: `5 0a`
    - Parse should fail because of trailing 'a'.
    - Output: `invalid`

12. **Empty String Argument**:
    - Input: `"" "0"`
    - Parse fails (no digits).
    - Output: `invalid`
