## Rust interface

The crate must expose the following public function at the root (`lib.rs` or `main.rs` depending on binary/lib structure, but typically the helper is in a library module and called by `main`):

```rust
pub fn dangling_loop_snapshot(value: i32, mode: u8) -> Option<i32>
```

**Call Sites:**
1.  **`main` (Binary entry point):** Parses command-line arguments (`argv[1]`, `argv[2]`) into integers. If parsing succeeds, it calls `dangling_loop_snapshot`. Based on the returned `Option<i32>`, it prints either the integer result or `"invalid"`.
2.  **Kani/Harness:** Calls `dangling_loop_snapshot` directly with arbitrary `i32` and `u8` inputs to verify invariants.

**Responsibility Breakdown:**
-   **Parsing & Validation:** Handled in `main` (CLI) or inside the pre-condition checks of `dangling_loop_snapshot`? The contract states: "Inside the helper, reject values outside `-99..=99` and modes other than 0 or 1 with `None`". Therefore, the **helper** is responsible for returning `None` for out-of-bounds inputs. However, the CLI also needs to detect *parse* failures (non-integer input).
-   **Computation:** Inside `dangling_loop_snapshot`.
-   **Synchronization:** None (single-threaded logic).
-   **Output:** Handled in `main` via `println!`.

## Observable behavior

**Input Consumption:**
1.  **CLI Mode:** Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
    -   Format: Base-10 integers, optional leading `+` or `-`, no whitespace.
    -   Constraints: `VALUE` must be in `-99..=99`. `MODE` must be `0` or `1`.
    -   Invalid inputs (wrong count, non-parseable strings, out-of-bounds numbers) result in printing `"invalid\n"` and exiting with status 0.
2.  **Helper Mode (`dangling_loop_snapshot`):** Accepts raw `i32` and `u8`.
    -   If `value < -99` or `value > 99`, returns `None`.
    -   If `mode != 0` and `mode != 1`, returns `None`.

**Output Specification:**
-   **Success (Valid input + Valid helper result):** Prints the computed integer followed by a newline (`\n`). Exit status 0. Stderr is empty.
-   **Failure (Invalid CLI args):** Prints `"invalid\n"`. Exit status 0. Stderr is empty.
-   **Helper Failure (Out of bounds passed to helper):** Returns `None`. `main` treats `None` as an invalid result and prints `"invalid\n"`.

**Repaired Behavior for Mode 1:**
The C source has undefined behavior in `mode == 1` because `view` points to a local variable `sample` that goes out of scope at the end of each loop iteration. The contract requires a specific *repaired* result: **Mode 1 must return `Some(value + 2)`**. This matches `value + step` where `step` is the final value (2).

**Exit Statuses:**
-   All paths exit with status **0**.

## Step-by-step implementation

1.  **Implement `dangling_loop_snapshot`:**
    -   **Pre-condition Checks:**
        -   Check if `value < -99 || value > 99`. If true, return `None`.
        -   Check if `mode != 0 && mode != 1`. If true, return `None`.
    -   **Computation Logic:**
        -   The C code iterates `step` from 0 to 2 (inclusive).
        -   It maintains a pointer `view` to either `last` (stack variable) or `sample` (loop-local variable).
        -   **Mode 0:** `last = sample`. `view` always points to `last`. After the loop, `*view` is the value of `last` from the last iteration (`step=2`). Result: `value + 2`.
        -   **Mode 1 (UB in C):** `view = &sample`. In C, `sample` is destroyed at the end of each iteration. The contract mandates the *repaired* behavior: return `value + 2`.
        -   **Rust Implementation:** Since both modes converge to `Some(value + 2)` in the safe/repaired definition, simply return `Some(value + 2)`.
        -   *Note:* While the logic converges, verify if intermediate steps matter for Kani proofs. The contract says "Copy each sample into the outer accumulator and return the final owned value". This implies the standard accumulation logic. Since `value + step` is monotonic, the last iteration (`step=2`) determines the result.
    -   **Return:** `Some(value + 2)`.

2.  **Implement CLI Parsing (in `main`):**
    -   Check `std::env::args().len() != 3`. If true, print `"invalid\n"` and exit 0.
    -   Retrieve `argv[1]` and `argv[2]` as strings.
    -   Parse `argv[1]` to `i32`:
        -   Use `s.trim().parse::<i32>()`. Note: The C code allows `+` prefix. Rust's default `parse` handles this, but ensure no whitespace is allowed *within* the number (rust `parse` stops at first invalid char, unlike C's `strtol` check for `\0`).
        -   **Strict Validation:** To match C's `end == text || *end != '\0'`, you must verify that the *entire* string was consumed.
        -   Helper function `parse_strict_int(s: &str, min: i32, max: i32) -> Option<i32>`:
            1.  If `s` is empty, return `None`.
            2.  Try `s.parse::<i32>()`. If parse error, return `None`.
            3.  Let the parsed value be `val`. Check if `-99 <= val <= 99` (for first arg) or `0 <= val <= 1` (for second arg).
            4.  **Crucial:** Verify that the string representation of `val` matches `s`. Because Rust's parser ignores leading whitespace by default (if not trimmed) and handles signs, we must ensure *exact* character match if we want to replicate C's strictness on "no whitespace". However, the prompt says "no whitespace" in arguments. Standard `args()` splits by space. So `argv[1]` shouldn't have surrounding spaces. But it might have internal? No, base-10 int.
            5.  Safer approach: Use `s.trim()`. If `trim` is empty, fail. Parse. Check range. Then check if the parsed integer converted back to string equals the original trimmed string? This handles "+1" vs "1" differences. C's `strtol` accepts "+1". Rust's `parse` accepts "+1". So this is fine.
    -   If parsing fails or ranges are violated, print `"invalid\n"` and exit 0.

3.  **Call Helper:**
    -   Call `dangling_loop_snapshot(value, mode)`.
    -   Match on result:
        -   `Some(res)` -> `println!("{}", res)`
        -   `None` -> `println!("invalid")`

4.  **Exit:**
    -   Return from main with exit code 0.

## Rust ownership and safety decisions

**C Pointers and UB:**
-   C mode 1 creates a dangling pointer by taking the address of a local variable `sample` inside a loop and using it after the loop scope ends.
-   In Rust, we **cannot** replicate this UB. We must implement the *repaired* behavior defined in the contract: Mode 1 returns `value + 2`.

**Type Choices:**
-   `value`: `i32`. Matches C `int` and CLI constraints.
-   `mode`: `u8`. The contract specifies `u8`. In `main`, parse to `u8`.
-   Return type: `Option<i32>` for the helper, allowing explicit handling of invalid internal state (though here it's just bounds).

**Ownership and Lifetime:**
-   No heap allocations or references are needed in the final safe Rust code. The logic is purely arithmetic.
-   String arguments from CLI have limited lifetime (`args()` returns `Args` iterator yielding `String`s or `&str` depending on version, but usually we collect or clone). Use `std::env::args().nth(1)` which returns `Option<String>`.

**Bounds and Conversions:**
-   Input validation in `main` is crucial because Kani calls the helper with *any* `i32`/`u8`. The helper must also enforce bounds to be robust if called directly.
-   The contract says: "Inside the helper, reject values outside `-99..=99` and modes other than 0 or 1".

**Trait Imports:**
-   `std::env::args`
-   `std::process::exit` (optional, can just return from main)

## Boundary cases and verification

**Test Cases for `dangling_loop_snapshot`:**
1.  `value: -99, mode: 0` -> `Some(-97)` (Valid lower bound)
2.  `value: 99, mode: 0` -> `Some(101)` (Valid upper bound)
3.  `value: -100, mode: 0` -> `None` (Out of bounds value)
4.  `value: 100, mode: 0` -> `None` (Out of bounds value)
5.  `value: 50, mode: 2` -> `None` (Invalid mode)
6.  `value: 50, mode: 0` -> `Some(52)` (Base case)
7.  `value: 50, mode: 1` -> `Some(52)` (Repaired UB case)

**Test Cases for CLI:**
1.  Input: `"0 0"` -> Output: `"2\n"`, Exit 0.
2.  Input: `"99 1"` -> Output: `"101\n"`, Exit 0.
3.  Input: `"-50 0"` -> Output: `"-48\n"`, Exit 0.
4.  Input: `"100 0"` -> Output: `"invalid\n"`, Exit 0 (C `parse_arg` fails range check).
5.  Input: `"0 2"` -> Output: `"invalid\n"`, Exit 0.
6.  Input: `"abc 0"` -> Output: `"invalid\n"`, Exit 0 (Parse error).
7.  Input: `"1"` -> Output: `"invalid\n"`, Exit 0 (Arg count mismatch).
8.  Input: `"+50 0"` -> Output: `"52\n"`, Exit 0 (Leading sign allowed).
9.  Input: `" 50 0"` -> Output: `"invalid\n"`? Or `"52\n"`? C's `strtol` skips leading whitespace? No, `parse_arg` checks `*text != '+' ...`. If `argv[1]` is `" 50"`, the first char is `' '`, which fails the check `*text != '+' && *text != '-' && (*text < '0' || *text > '9')`. So it returns 0. Thus, input `" invalid\n"` with leading space in arg is **"invalid\n"**.
    -   *Correction on CLI parsing:* `std::env::args()` does not trim whitespace from arguments. If the user passes `" 50"`, the string is `" 50"`. The first char is `' '`. My `parse_strict_int` logic above must strictly reject non-digit/non-sign starts at index 0.
    -   Refinement: Check `s.as_bytes()[0]`. It must be `+`, `-`, or `'0'..='9'`.

**Verification Properties:**
-   Helper must return `None` for any `mode > 1`.
-   Helper must return `None` for `value` outside `[-99, 99]`.
-   CLI must reject arguments with leading whitespace.
-   Exit code is always 0.
