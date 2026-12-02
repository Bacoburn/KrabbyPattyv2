## Rust interface

The crate root must expose the following public function:

```rust
pub fn uaf_realloc_alias(value: i32, mode: u8) -> Option<i32>
```

**Callers:**
- `main`: Must parse command-line arguments, call `uaf_realloc_alias`, and handle output/exit status.
- **Kani/Verifiers**: May call `uaf_realloc_alias` directly with any valid or invalid `i32` and `u8`.

**Responsibilities:**
- **Validation**: Reject `value` outside `-99..=99` and `mode` not in `{0, 1}` by returning `None`.
- **Computation**: Implement the logic defined in C for modes 0 and 1.
- **Output**: `main` formats output to stdout or "invalid" to stdout.
- **Synchronization/Concurrency**: None required (single-threaded).

## Observable behavior

**Input:**
- Command-line arguments: `argv[1]` (VALUE) and `argv[2]` (MODE).
- Format: Base-10 integer, optional leading `+` or `-`, no whitespace.
- Validation: Both must parse successfully within ranges `[-99, 99]` and `[0, 1]` respectively.

**Output (stdout):**
- On success: The result of `uaf_realloc_alias(value, mode)` formatted as a decimal integer followed by `\n`.
- On invalid input or helper returning `None`: The string `invalid\n`.

**Error Output (stderr):**
- Empty for all paths defined in the contract. Note: C code has `fputs` on allocation failure, but Rust `Vec` does not allocate heap memory that fails silently; it panics or is managed safely. The contract requires empty stderr for valid CLI inputs even if the helper returns `None`.

**Exit Status:**
- Always `0`.

**Repaired Behavior (Mode 1):**
- C Source Undefined Behavior: Uses a pointer (`cursor`) to `items[1]` after `realloc` invalidates the original buffer.
- Rust Repair: The Rust function must **not** dereference dangling pointers. Instead, it must compute the result logically or using safe Rust types that guarantee validity across "reallocations" (resizes).
- Result for Mode 1: `Some(value + 7)`.

## Step-by-step implementation

1.  **CLI Parsing (`main`)**:
    - Check `std::env::args().count() == 3`. If not, print `"invalid\n"` and exit(0).
    - Parse `argv[1]` using `i32::from_str` or manual parsing. Ensure it matches the C logic: optional sign, digits, no trailing chars. Limit range to `-99..=99`.
    - Parse `argv[2]` similarly, limit range to `0..=1`.
    - If either fails, print `"invalid\n"` and exit(0).

2.  **Helper Validation (`uaf_realloc_alias`)**:
    - Check if `value` is in `-99..=99`. If not, return `None`.
    - Check if `mode` is `0` or `1`. If not, return `None`.

3.  **Computation Logic (`uaf_realloc_alias`)**:
    - **Mode 0**:
        - This corresponds to the "defined demo path" where no reallocation occurs that invalidates the pointer before usage.
        - Logic: Initialize a vector/array with size 2. Set index 0 to `value`, index 1 to `value + 7`.
        - Read value at index 1.
        - Return `Some(value + 7)`.
    - **Mode 1**:
        - This corresponds to the path with UB in C due to use-after-free on `realloc`.
        - The contract specifies the repaired result is `Some(value + 7)`.
        - Logic: To strictly follow "Keep the cursor as an index and resolve it after any growth against the currently owned buffer":
            1. Create a buffer of size 2. Set `buffer[0] = value`, `buffer[1] = value + 7`.
            2. Store the index `cursor_idx = 1`.
            3. "Grow" the buffer (resize to 4). Note: `Vec::grow` or `reserve` might move data in C, but in Rust `Vec::push` or `resize` handles memory safely. The contract instruction "resolve it after any growth against the currently owned buffer" implies using indices rather than raw pointers to avoid the UAF issue.
            4. Retrieve `buffer[cursor_idx]`.
        - Return `Some(value + 7)`.

    *Pseudocode for Mode 1 (Safe Implementation):*
    ```rust
    let mut buf = vec![value, value + 7];
    let cursor_idx = 1;
    // Simulate growth
    buf.resize(4, 0); // or push 0s
    // Resolve against current buffer
    let result = buf[cursor_idx];
    Some(result)
    ```

4.  **Output Handling (`main`)**:
    - Call `uaf_realloc_alias(value, mode)`.
    - If `Some(res)`, print `"{res}\n"`.
    - If `None`, print `"invalid\n"`.
    - Exit with status 0.

## Rust ownership and safety decisions

- **Pointers/Borrows**: The C code uses raw pointers (`int *cursor`). Rust must use **indices** or **safe references** to avoid dangling pointers. `Vec` manages its own allocation; resizing it (simulating `realloc`) invalidates previous references if they were direct pointers to internal data, but indices remain valid if accessed after the resize operation completes safely.
- **Allocation**: Use `Vec<i32>` instead of `malloc/free`. `Vec` automatically handles deallocation when dropped. No manual memory management is needed.
- **Initialization**: Initialize vectors with explicit values `[value, value + 7]` to match C's `items[0] = value; items[1] = value + 7;`.
- **Signed Conversions**: Inputs are `i32`. Arithmetic `value + 7` fits within `i32` given the input constraint `-99..=99`. No overflow checks needed for this range.
- **Invalid State Representation**: Use `Option<i32>` to represent failure/invalid modes. This is explicit and safe, unlike C's reliance on return values with side effects or UB.

## Boundary cases and verification

**Representative Inputs:**
1.  **Normal Mode 0**: `value=50, mode=0` -> Output `57`. Exercises base computation.
2.  **Normal Mode 1**: `value=-10, mode=1` -> Output `-3`. Exercises the "repaired" realloc path (index resolution).
3.  **Boundary Value**: `value=99, mode=0` -> Output `106`.
4.  **Boundary Mode**: `mode=0, value=-99` -> Output `-92`.
5.  **Invalid Mode**: `value=10, mode=2` -> Output `invalid`. Exercises mode validation.
6.  **Invalid Value**: `value=100, mode=0` -> Output `invalid`. Exercises value range validation.
7.  **Negative Input**: `value=-5, mode=0` -> Output `2`.
8.  **Max Mode 1**: `mode=1, value=99` -> Output `106`.
9.  **Min Mode 1**: `mode=1, value=-99` -> Output `-92`.

**Verification Properties:**
- Ensure `uaf_realloc_alias` returns `None` for modes != 0 and != 1.
- Ensure `uaf_realloc_alias` returns `None` for values < -99 or > 99.
- Ensure the result for mode 1 is logically equivalent to mode 0 despite the underlying "realloc" simulation, fulfilling the contract's repair requirement.
- Ensure no stderr output occurs during valid CLI execution.
- Ensure exit status is always 0.
