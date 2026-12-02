## Rust interface

**Public API (Crate Root):**
*   `pub fn double_free_fallthrough(value: i32, mode: u8) -> Option<i32>`
    *   Called by `main`.
    *   Contains all validation (`-99..=99`, modes `0/1`).
    *   Contains the core logic (addition of 13).

**Main Function:**
*   Parses CLI arguments `VALUE` and `MODE`.
*   Calls `double_free_fallthrough`.
*   Prints result or "invalid".

**Responsibility Distribution:**
1.  **Parsing:** `main` uses `std::env::args`, `str::parse`, and bounds checking.
2.  **Validation & Computation:** `double_free_fallthrough` handles range checks on `value` and `mode`. It returns `None` for invalid inputs. It returns `Some(value + 13)` for valid inputs.
3.  **Synchronization:** None required (single-threaded).
4.  **Output:** `main` prints to stdout; no stderr output in success/error paths per contract.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   If `argc != 3`, output "invalid\n" to stdout and exit 0.
*   Arguments are base-10 integers with optional leading `+` or `-`. No whitespace allowed inside the number.
*   `VALUE` range: `-99` to `99`.
*   `MODE` range: `0` to `1`.

**Parsing Rules:**
*   Uses standard integer parsing. Trailing characters (other than `\0`) cause rejection. Leading signs are allowed.
*   If parsing fails for either argument, or if values are out of the specific ranges defined above, output "invalid\n" and exit 0.

**Output Behavior:**
*   **Success:** Prints `<result>\n` to stdout. `result = value + 13`. Exit status 0.
*   **Invalid Input/Args:** Prints "invalid\n" to stdout. Exit status 0. Empty stderr.
*   **Mode 1 (Undefined Behavior in C):** The contract mandates a "repaired" behavior. Instead of double-freeing, the function simply returns `Some(value + 13)` without any allocation/deallocation logic that could cause UB.

## Step-by-step implementation

1.  **Implement `double_free_fallthrough`:**
    *   **Validation:** Check if `mode` is not `0` and not `1`. If so, return `None`.
    *   **Validation:** Check if `value < -99` or `value > 99`. If so, return `None`.
    *   **Computation:** Compute `result = value + 13_i32`. Note: Since `value` is bounded by `[-99, 99]`, `value + 13` will be in `[-86, 112]`, which fits safely within `i32` without overflow.
    *   **Return:** Return `Some(result)`.
    *   *Note:* Do not use `Box`, `Vec`, or raw pointers. The "double free" issue is eliminated by using safe scalar types and avoiding manual memory management.

2.  **Implement `main`:**
    *   Use `std::env::args()` to get arguments.
    *   Check length of iterator. If `< 3`, print "invalid\n", exit 0.
    *   Extract `argv[1]` as `value_str` and `argv[2]` as `mode_str`.
    *   **Parse VALUE:**
        *   Try `value_str.parse::<i32>()`.
        *   On error, print "invalid\n", exit 0.
        *   Check if parsed `value` is in `-99..=99`. If not, print "invalid\n", exit 0.
    *   **Parse MODE:**
        *   Try `mode_str.parse::<u8>()`.
        *   On error, print "invalid\n", exit 0.
        *   Check if parsed `mode` is `0` or `1`. If not, print "invalid\n", exit 0.
    *   **Call Helper:**
        *   Call `double_free_fallthrough(value, mode)`.
    *   **Output Result:**
        *   If `Some(res)`, print `{res}\n`.
        *   If `None`, print "invalid\n".
        *   Exit 0.

## Rust ownership and safety decisions

**C Memory Issues & Rust Translation:**
*   The C code uses `malloc`/`free` in `compute`. This is the source of the double-free UB in Mode 1.
*   **Decision:** Abandon pointer-based state entirely. Use `i32` directly. There is no need for heap allocation to store a single integer that is immediately read into a local variable.
*   **Ownership:** The `value: i32` and `mode: u8` are passed by value (Copy types). They do not require explicit drop management beyond the end of the function scope.
*   **Safety:** By avoiding pointers, we eliminate dangling pointer risks, use-after-free, and double-free vulnerabilities inherently.

**Type Choices:**
*   `i32`: Standard 32-bit signed integer. Safe for the range `-99..=99` and the resulting `value + 13`.
*   `u8`: Unsigned 8-bit integer for `mode`. Contract restricts to `0, 1`.

**Bounds Checks:**
*   Explicit checks for `[-99, 99]` in the helper are required because Kani tests beyond CLI limits.
*   CLI parsing must also enforce these limits to match the "invalid" output behavior.

## Boundary cases and verification

**Representative Inputs:**
1.  **Valid Mode 0:** `50 0` -> `double_free_fallthrough(50, 0)` returns `Some(63)`. Output: `63\n`.
2.  **Valid Mode 1 (Repaired):** `50 1` -> `double_free_fallthrough(50, 1)` returns `Some(63)`. Output: `63\n`. (C would UB here; Rust is safe).
3.  **Negative Value:** `-99 0` -> `Some(-86)`. Output: `-86\n`.
4.  **Max Positive:** `99 1` -> `Some(112)`. Output: `112\n`.
5.  **Invalid Mode (2):** `50 2` -> Helper returns `None`. Output: `invalid\n`.
6.  **Invalid Value (Overflow/Range):** `100 0` -> Parse success, range check fails in helper or CLI. Output: `invalid\n`.
7.  **Non-integer Input:** `abc 0` -> Parse error. Output: `invalid\n`.
8.  **Missing Args:** `50` only -> Arg count check fails. Output: `invalid\n`.
9.  **Leading Sign:** `+50 0` -> Parse success. Output: `63\n`.

**Verification Properties:**
*   The helper must return `None` for any `mode` other than `0, 1`.
*   The helper must return `None` for any `value` outside `-99..=99`.
*   The result `value + 13` must never overflow `i32` given the pre-validated input range.
*   Exit status must always be `0` (as per CLI contract, even on "invalid" input).
