## Rust interface

The crate root must expose a single public function:

```rust
pub fn double_free_close_twice(value: i32, mode: u8) -> Option<i32>
```

**Callers and Responsibilities:**
*   **`main`**: Parses `argv[1]` (value) and `argv[2]` (mode) from standard CLI arguments. It invokes `double_free_close_twice`. It prints the result:
    *   If `Some(val)`: prints `{val}\n`.
    *   If `None`: prints `invalid\n`.
    *   Exit status is always `0`. `stderr` must be empty on all paths.
*   **Helper (`double_free_close_twice`)**:
    *   **Validation**: Rejects if `value` is not in `-99..=99` or `mode` is not `0` or `1`. Returns `None`.
    *   **Computation/Ownership**: Computes `value + 11`. Manages a single allocation to simulate the C handle's buffer. Ensures the "close" logic prevents double-free by clearing the handle state after the first close, regardless of mode.
    *   **Repaired Behavior**: For `mode == 1`, instead of crashing (C UB), it returns the computed value safely as if the second close was a no-op on an already-closed/nil handle.

## Observable behavior

**Input Consumption:**
*   Expects exactly 3 command-line arguments (`argc == 3`).
*   `argv[1]`: Base-10 integer string. Optional leading `+` or `-`. No whitespace allowed inside. Range: `-99` to `99`.
*   `argv[2]`: Base-10 integer string. Same formatting rules as above. Range: `0` to `1`.
*   If `argc != 3`, or parsing fails for either argument (invalid chars, out of range, trailing data), the program prints `invalid` and exits with status 0.

**Output:**
*   **Success (`Some`)**: Prints the integer result followed by a newline (`\n`). Example: `42\n`.
*   **Failure/Invalid (`None`)**: Prints `invalid` followed by a newline (`\n`).

**Exit Status:**
*   Always `0` (success). No non-zero exit codes are defined in the contract or C source for this specific logic.

**Edge Cases & Defaults:**
*   Empty `argv` strings are invalid (parsing returns false).
*   Leading zeros are valid in parsing (e.g., `+05` is 5).
*   Mode `1` in C has UB (double free of the stack-allocated handle's buffer pointer after it was freed). The contract repairs this by simply returning the computed value, simulating that the second close does not corrupt state or crash.

## Step-by-step implementation

1.  **Implement `main`**:
    *   Access `std::env::args()`. Convert to a vector or iterator.
    *   Check length is 3. If not, print `invalid\n`, exit(0).
    *   Extract `argv[1]` and `argv[2]` as strings.
    *   **Parse Value**: Use `i32::from_str_radix(arg1, 10)` or manual parsing respecting the C `parse_arg` logic (optional sign, digits only, end of string). Validate range `-99..=99`. On failure, print `invalid\n`, exit(0).
    *   **Parse Mode**: Parse `arg2` similarly as `u8`. Validate range `0..=1`. On failure, print `invalid\n`, exit(0).
    *   Call `double_free_close_twice(value, mode)`.
    *   Match the result:
        *   `Some(res)` -> `println!("{}", res);`
        *   `None` -> `println!("invalid");`

2.  **Implement `double_free_close_twice`**:
    *   **Validation Check**:
        *   If `value < -99 || value > 99`, return `None`.
        *   If `mode != 0 && mode != 1`, return `None`.
    *   **Allocation & Handle Creation**:
        *   Simulate the C `allocate(sizeof(int))`. In Rust, use `Box::new(0i32)` or a mutable `Vec<i32>` with capacity 1. To strictly mimic the "pointer" semantics for the close logic, use an `Option<Box<i32>>` representing the handle's buffer.
        *   Let `let mut handle_buf = Some(Box::new(0));`
    *   **Computation**:
        *   Dereference the box to compute: `let result = value + 11;` (Note: C stores `value + 11` in the buffer and returns it. We can just compute it directly since no side effects on the buffer content are read back other than the initial write).
        *   Store `result` if necessary for demonstration, or just keep it in register. The C code writes to memory then reads it back. In safe Rust, we can skip the intermediate storage if we prove equivalence, but to respect the "handle" abstraction, we might store it: `*handle_buf.as_ref().unwrap() = result; let result = *handle_buf.as_ref().unwrap();`.
    *   **First Close (Always happens)**:
        *   The C code calls `close_handle(&handle)` which frees `buffer`.
        *   In Rust, simulate this by taking the box out of the option to drop it.
        *   `let _dropped = handle_buf.take();` (This drops the inner Box, freeing the memory).
    *   **Second Close (Mode 1 specific in C)**:
        *   If `mode == 1`, C calls `close_handle` again on the now-dangling pointer. This is UB.
        *   **Repair**: The contract specifies returning the result safely. Since `handle_buf` is now `None` (due to `.take()`), we do nothing here. This effectively makes the second close a no-op, preventing double-free/UB.
    *   **Return**: Return `Some(result)`.

3.  **Concurrency/Synchronization**:
    *   None required. The program is single-threaded.

## Rust ownership and safety decisions

*   **Pointer Simulation**: C uses raw pointers (`void*`, `int*`). In safe Rust, we use `Box<T>` or `Option<Box<T>>` to manage heap allocation and deallocation explicitly.
*   **Ownership Transfer**: The "handle" owns the buffer. By using `Option<Box<i32>>`, we can transfer ownership out (and drop it) via `.take()`. Once taken, the handle is empty (`None`), preventing double-free because a subsequent attempt to access the buffer would require a `Some`, which is no longer present.
*   **Bounds Checking**: The contract requires validation of input ranges *before* computation. This must be done in the helper itself because Kani may call it with out-of-bounds values directly. `main` also validates CLI args, but the helper is the source of truth for logic safety.
*   **Overflow**: `value + 11`. Since `value` is checked to be `-99..=99`, `value + 11` results in `-88..=110`. This fits safely within `i32` (and `i16`, `u32`). No wrapping or overflow checks are strictly necessary for correctness, but standard arithmetic is fine.
*   **Parsing**: Do not rely on `i32::from_str_radix` alone if it accepts wider ranges than `-99..=99`. The contract requires strict rejection. Parse into `i64` or `long` first (simulating C's `strtol`), check bounds, then cast to `i32`. Alternatively, parse to `i32` and then check the range. Since `i32` parsing is robust, checking `value >= -99 && value <= 99` after parsing is sufficient and safe.

## Boundary cases and verification

| Input (`VALUE MODE`) | Expected Output | Reason/Branch Exercised |
| :--- | :--- | :--- |
| `0 0` | `11` | Normal path, mode 0, first close only simulated. |
| `99 0` | `110` | Max valid value. |
| `-99 0` | `-88` | Min valid value. |
| `0 1` | `11` | Mode 1 repair: second close is suppressed/no-op. |
| `99 1` | `110` | Max value in mode 1. |
| `-99 1` | `-88` | Min value in mode 1. |
| `100 0` | `invalid` | Value out of range (-99..=99). |
| `-100 0` | `invalid` | Value out of range. |
| `0 2` | `invalid` | Mode out of range (0,1 only). |
| `0 -1` | `invalid` | Mode out of range. |
| `abc 0` | `invalid` | Non-integer value. |
| `0 xyz` | `invalid` | Non-integer mode. |
| `10 0 extra` | `invalid` | Too many arguments (argc != 3). |
| `10` | `invalid` | Too few arguments. |

**Properties to Check:**
*   Helper rejects all inputs outside `-99..=99` for value and `{0,1}` for mode with `None`.
*   Helper returns `Some(value + 11)` for valid inputs.
*   Mode 1 does not cause memory corruption or panic (simulated by safe handle management).
*   CLI correctly maps parse failures to `invalid` output.
