## Rust interface

**Public Interface:**
```rust
pub fn uninit_heap_field(value: i32, mode: u8) -> Option<i32>
```

**Call Sites:**
- `main`: Reads CLI arguments, calls `uninit_heap_field`, prints result.
- **Parsing**: Done in `main` (or a private helper) before calling the public function. The contract requires rejecting values outside `-99..=99` for `value` and modes other than `0` or `1` with `None`. Note: The CLI *also* treats invalid inputs as "invalid" string output, but the function signature explicitly says to return `None`. The prompt clarifies: "Print `invalid` ... for invalid arguments or `None`." This implies the CLI layer handles the translation of `None` to "invalid". However, strictly following the function contract: `uninit_heap_field` returns `None` for out-of-bounds value/mode.
- **Computation**: Inside `uninit_heap_field`.
- **Output**: Done in `main`.

**Module Structure:**
- `src/main.rs`: Contains `main`, argument parsing, and calls `uninit_heap_field`.
- `src/lib.rs` (or just exported from root): Exports `pub fn uninit_heap_field(...)`.

## Observable behavior

**Input Consumption:**
- **CLI**: Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
- **Format**: Base-10 integers, optional leading sign (`+`/`-`), no whitespace.
- **Validation in C (and replicated in Rust CLI)**:
  - `argv` count must be exactly 3.
  - First arg (`value`) range: `-99..=99`.
  - Second arg (`mode`) range: `0..=1`.
  - Parsing fails if string is not numeric, has trailing characters, or is out of range.

**Function Behavior (`uninit_heap_field`):**
- **Input Validation**: The contract states the helper rejects values outside `-99..=99` and modes other than 0/1 with `None`. *Crucially*, since Kani calls this directly, it must handle all `i32`/`u8` inputs.
    - If `mode != 0 && mode != 1`: Return `None`.
    - If `value < -99 || value > 99`: Return `None`. (Though the C code doesn't check bounds inside `compute`, the *Rust contract* requires the helper to reject these with `None`).
- **Mode 0**: Computes `2 * value + 4`. Returns `Some(result)`.
- **Mode 1**: Returns `None` (Repaired behavior for UB).

**Output:**
- **Success (Mode 0, valid inputs)**: Prints the integer result followed by `\n` to stdout. Exit status 0.
- **Failure (Mode 1 or invalid CLI args)**: Prints `invalid\n` to stdout. Exit status 0.
- **Stderr**: Always empty.

**Edge Cases:**
- Overflow in `2 * value + 4`: Since `value` is clamped to `-99..=99` by the contract's pre-condition for valid computation, `2 * 99 + 4 = 202` and `2 * -99 + 4 = -194`. These fit easily in `i32`. No overflow checks needed for the valid path.
- Empty input: Handled by parsing logic (returns failure).

## Step-by-step implementation

1. **Define Public Helper**:
   Create `pub fn uninit_heap_field(value: i32, mode: u8) -> Option<i32>`.

2. **Implement Validation inside Helper**:
   - Check if `mode != 0` and `mode != 1`. If true, return `None`.
   - Check if `value < -99` or `value > 99`. If true, return `None`.

3. **Implement Computation Logic (Mode 0)**:
   - Calculate `result = 2 * value + 4`.
   - Return `Some(result)`.

4. **Handle Mode 1**:
   - Return `None` immediately (repairs the UB access of uninitialized `adjustment`).

5. **Implement CLI in `main`**:
   - Parse `std::env::args()`. Check `argc == 3`.
   - Parse `argv[1]` into `i32`:
     - Use `s.parse::<i32>()`.
     - Verify range `-99..=99`.
   - Parse `argv[2]` into `u8` (or `i32` then cast):
     - Use `s.parse::<u8>()` or `parse::<i32>()` and check `0..=1`.
   - If parsing fails or ranges invalid, print `"invalid"` and exit 0.
   - Call `uninit_heap_field(value, mode)`.
   - If result is `Some(n)`, print `{n}\n`.
   - If result is `None` (which includes Mode 1), print `"invalid"`.

6. **Refinement on CLI Parsing vs Helper Validation**:
   The contract says: "Inside the helper, reject values outside `-99..=99` and modes other than 0 or 1 with `None`".
   It also says: "Print `invalid` ... for invalid arguments or `None`."
   
   *Strategy*: To satisfy both the contract's internal validation requirement and the CLI output requirement, the simplest path is:
   - Let the CLI parse broadly (any integer).
   - Pass to `uninit_heap_field`.
   - `uninit_heap_field` returns `Some(res)` for valid mode 0 in range, `None` otherwise.
   - In `main`, if `Some(res)`, print `res`. Else print `"invalid"`.
   
   *However*, the C code does strict parsing (`strtol` with range checks). We should replicate the CLI's strictness to match the "CLI contract specifies formatting".
   
   *Revised Steps for Main*:
   1. Parse arg1 as `i32`. If invalid, go to failure.
   2. Check if `arg1` is in `-99..=99`. If not, go to failure.
   3. Parse arg2 as `u8` (or `i32` 0/1). If invalid, go to failure.
   4. Call `uninit_heap_field(value, mode)`.
   5. If result is `Some(v)`, print `v`. Else print `"invalid"`.

## Rust ownership and safety decisions

- **Memory Allocation**: The C code uses `malloc`/`free`. In Safe Rust, we do *not* need explicit heap allocation for this logic because the "uninitialized field" UB is conceptual/logical in the translation. We simply replicate the control flow.
  - If we were simulating the *exact* memory layout, we would use a `struct Report` with `MaybeUninit`. However, the contract asks to "Construct a fully initialized record or use an optional adjustment that can explicitly be missing."
  - **Decision**: Use a fully initialized struct or simple arithmetic. Since `adjustment` is effectively "missing" (UB) in Mode 1, and we repair it by returning `None`, we don't need `MaybeUninit`. We just use the conditional logic.
  - If strict simulation of the C structure were required for proof harnesses, one might define:
    ```rust
    struct Report {
        base: i32,
        adjustment: Option<i32>, // Repairs UB by making missing explicit
    }
    ```
    But `uninit_heap_field` is simple arithmetic. The prompt says "Construct a fully initialized record...". Let's stick to the simplest safe equivalent unless the proof requires memory inspection. Given "Scale the detail to the program's complexity", this is low complexity. Simple arithmetic is preferred for the function itself.

- **Types**:
  - `value: i32`
  - `mode: u8`
  - Return `Option<i32>`

- **Bounds Checks**:
  - The contract enforces `-99..=99` inside the helper. This is a logical bound check, not necessarily an array bounds check, but it prevents overflow if the domain were larger (though `i32` overflow won't happen here).
  - Signed conversion: Input strings are parsed directly to `i32`.

- **No Raw Pointers**: Avoid `*mut` or `unsafe` blocks. The "uninitialized" aspect is handled by returning `None` for the invalid mode, effectively discarding the hypothetical uninitialized read.

## Boundary cases and verification

**Representative Inputs:**
1. **Valid Mode 0, Positive**: `50 0` -> `uninit_heap_field(50, 0)` -> `Some(104)`. Output: `104\n`.
2. **Valid Mode 0, Negative**: `-50 0` -> `uninit_heap_field(-50, 0)` -> `Some(-96)`. Output: `-96\n`.
3. **Valid Mode 0, Zero**: `0 0` -> `uninit_heap_field(0, 0)` -> `Some(4)`. Output: `4\n`.
4. **Valid Mode 1 (UB Repair)**: `50 1` -> `uninit_heap_field(50, 1)` -> `None`. Output: `invalid\n`.
5. **Out of Range Value**: `100 0` -> Fails CLI check or Helper check? Contract says Helper rejects it with `None`. If CLI also rejects, same result (`invalid`). Let's ensure Helper handles it to satisfy Kani. Output: `invalid\n`.
6. **Invalid Mode**: `50 2` -> Helper rejects mode != 0,1. Returns `None`. Output: `invalid\n`.
7. **Invalid Input Format**: `abc 0` -> CLI parse fails. Output: `invalid\n`.
8. **Missing Arg**: `50` only -> argc != 3. Output: `invalid\n`.

**Verification Properties:**
- **Kani Check**: The proof will call `uninit_heap_field` with arbitrary `i32` and `u8`.
  - Ensure `mode == 2` returns `None`.
  - Ensure `value == 100` returns `None`.
  - Ensure `value == -99, mode == 0` returns `Some(-194)`.
  - Ensure `value == 99, mode == 0` returns `Some(202)`.
- **No Undefined Behavior**: The translation must not perform any actual uninitialized reads. Returning `None` for Mode 1 is the repaired behavior.
