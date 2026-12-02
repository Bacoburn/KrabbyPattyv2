## Rust interface

The crate root must expose the following public function:

```rust
pub fn div_zero_weighted_mean(value: i32, mode: u8) -> Option<i32>
```

**Callers and Responsibilities:**
1.  **`main` (CLI Entry Point):**
    *   Parses `std::env::args()`.
    *   Validates argument count (exactly 3 tokens: prog, value, mode).
    *   Converts string tokens to integers using standard library parsing with strict bounds checking.
    *   Calls `div_zero_weighted_mean(value, mode)`.
    *   Routes output based on the `Option<i32>` result.
2.  **`div_zero_weighted_mean` (Helper):**
    *   Implements the core logic defined in the contract.
    *   Must perform its own internal range checks for safety when called by verifiers (Kani) with arbitrary inputs.
    *   Returns `None` if inputs are invalid or if the mode triggers the "division error" path.

## Observable behavior

**Input Consumption:**
*   Read from command-line arguments (`std::env::args()`).
*   Expect exactly two arguments after the program name.
*   Each argument is a base-10 integer string with an optional leading `+` or `-`.
*   **Validation:** No trailing whitespace or characters allowed. The parser must ensure the entire string is consumed.

**Numeric Constraints:**
*   `value`: Must be in range `-99..=99`.
*   `mode`: Must be `0` or `1`.

**Output Rules (stdout only, exit status 0):**
1.  **Invalid Arguments:** If argument count is wrong, parsing fails (non-integer, out of range `-99..=99` for value, out of range `0..=1` for mode), print `"invalid"` followed by a newline.
2.  **Valid Inputs, Helper Returns `Some(v)`:** Print `v` followed by a newline.
3.  **Valid Inputs, Helper Returns `None`:** Print `"division error"` followed by a newline.

**Error Paths:**
*   `stderr` remains empty in all cases.
*   Exit status is always `0`, even for invalid inputs or division errors as per the contract ("Print `invalid` ... and a newline"). *Note: The C source returns 0 for invalid args, and the contract preserves this behavior.*

## Step-by-step implementation

1.  **Implement `div_zero_weighted_mean`:**
    *   **Precondition Check:** Validate `value` is in `-99..=99`. If not, return `None`.
    *   **Precondition Check:** Validate `mode` is `0` or `1`. If not, return `None`.
    *   **Mode 1 Path:**
        *   Identify the weights: $w_1 = 1$, $w_2 = -1$.
        *   Compute numerator: $num = w_1 \cdot value + w_2 \cdot (2 \cdot value + 1)$.
            *   Note: In C, this evaluates to `value - (2*value + 1) = -value - 1`.
        *   Compute denominator: $den = w_1 + w_2 = 0$.
        *   Contract requires returning `None` for this case (repairing the UB). Do **not** perform division. Return `None`.
    *   **Mode 0 Path:**
        *   Identify weights: $w_1 = 2$, $w_2 = 1$.
        *   Sum of weights: $S = w_1 + w_2 = 3$.
        *   Numerator calculation:
            *   Compute `first_part = 2_i32 * value`.
            *   Compute `second_part = 1_i32 * (2 * value + 1)`.
            *   Alternatively, use the simplified contract formula: `(4 * value + 1) / 3`.
            *   **Strict Adherence:** To match the C logic exactly before division, calculate total weight sum first. However, the contract explicitly states: "Mode 0 returns `Some((4 * value + 1) / 3)`". Use this simplified arithmetic for clarity and correctness, ensuring it matches the weighted mean definition provided in the contract.
            *   Let $N = 4 \cdot value + 1$.
            *   Check if $N$ is divisible by 3? No, the C code uses integer division (`/`). So `Some(N / 3)`.
        *   Return `Some(result)`.

2.  **Implement `main`:**
    *   Get arguments via `std::env::args().collect::<Vec<String>>();`.
    *   Check length == 3. If not, print `"invalid\n"` and return 0.
    *   Parse `args[1]` (value):
        *   Use `i32::from_str_radix(&s, 10)` or `s.parse::<i32>()`.
        *   Check for parse error. If fail, print `"invalid\n"`, return 0.
        *   Check bounds `-99..=99`. If out of bounds, print `"invalid\n"`, return 0.
    *   Parse `args[2]` (mode):
        *   Use `u8::from_str_radix(&s, 10)` or `s.parse::<u8>()`.
        *   Check for parse error. If fail, print `"invalid\n"`, return 0.
        *   Check if value is not 0 or 1. If so, print `"invalid\n"`, return 0.
    *   Call `div_zero_weighted_mean(value, mode)`.
    *   Pattern match on result:
        *   `Some(v)` -> `println!("{}", v);`
        *   `None` -> `println!("division error");`
    *   Return 0.

## Rust ownership and safety decisions

*   **Integer Parsing:** Use `s.parse::<i32>()` and `s.parse::<u8>()`. These return `Result<T, ParseIntError>`. Handle errors by falling through to the "invalid" path in `main`.
*   **Bounds Checking:** The helper `div_zero_weighted_mean` must check `value` range explicitly. The contract states: "Kani calls this function directly across the full `i32` and `u8` domains." This implies the helper must be defensive.
*   **Arithmetic Overflow:**
    *   In Mode 0, calculation `(4 * value + 1)` for `value = -99` is `-395`, well within `i32`. For `value = 99`, it is `397`. Safe.
    *   In Mode 1 (C logic), `2 * value + 1` max `199`, min `-197`. `total` calculation also safe.
    *   No wrapping needed for this specific range, but using standard `/` operator on signed integers is correct for truncating toward zero as in C.
*   **Option Usage:** The return type `Option<i32>` cleanly maps the defined "error" state (Mode 1/Division by Zero) to a safe Rust concept without requiring panic or separate error codes.
*   **Memory Safety:** No heap allocations are required for the core logic. Vectors of strings are used briefly for CLI args, dropped at end of scope.

## Boundary cases and verification

| Input (value, mode) | Expected Result | Branch/Invariant |
| :--- | :--- | :--- |
| `(0, 0)` | `Some(0)` | Min value boundary; Mode 0 path. `(4*0+1)/3 = 0`. |
| `(99, 0)` | `Some(132)` | Max value boundary; Mode 0 path. `(396+1)/3 = 132`. |
| `(-99, 0)` | `Some(-132)` | Min value boundary (negative); Mode 0 path. `(-396+1)/3 = -132` (integer division). |
| `(50, 1)` | `"division error"` | Mode 1 path; triggers `None` return. |
| `(-50, 1)` | `"division error"` | Mode 1 path; triggers `None` return. |
| `(100, 0)` | `"invalid"` | Value out of bounds (-99..=99). |
| `(-100, 0)` | `"invalid"` | Value out of bounds. |
| `(50, 2)` | `"invalid"` | Mode out of bounds (must be 0 or 1). |
| `(50, -1)` | `"invalid"` | Mode parse error/invalid for u8 if parsed strictly, or handled by parser. |
| `("", 0)` | `"invalid"` | Parse failure. |
| `("abc", 0)` | `"invalid"` | Parse failure. |
| `(50)` | `"invalid"` | Wrong arg count in CLI. |
| `(50, 0, extra)` | `"invalid"` | Wrong arg count in CLI. |

**Verification Properties:**
1.  Helper returns `None` exactly when `mode == 1`.
2.  Helper returns `Some(v)` exactly when `mode == 0` and `v = (4*value + 1) / 3`.
3.  Helper returns `None` for out-of-range inputs.
4.  CLI outputs `"invalid"` for any syntax or range error.
5.  CLI outputs `"division error"` for valid inputs where helper returns `None`.
