## Rust interface

The crate must expose exactly one public function at the root level:

```rust
pub fn str_strncpy_truncation(value: i32, mode: u8) -> Option<i32>
```

**Caller Responsibilities:**
*   `main` is responsible for parsing `argv[1]` and `argv[2]` from stdin/command-line arguments.
*   `main` must call `str_strncpy_truncation` with the parsed values.
*   `main` handles printing: if the result is `Some(v)`, print `v` followed by a newline; if `None`, print `invalid` followed by a newline.
*   All exit statuses are 0. stderr remains empty.

**Internal Structure:**
*   No other public functions are required.
*   The logic for "Mode 0" and "Mode 1" mapping to string prefixes "OK" and "READY" is internal implementation detail of the helper. The contract explicitly requires using the *length* of these logical prefixes (2 for "OK", 3 for "READY") as the offset added to `value`.

## Observable behavior

**Input Consumption:**
*   Reads two command-line arguments (`argv[1]`, `argv[2]`).
*   **Argument Format:** Base-10 integer, optional leading `+` or `-`, no whitespace.
*   **Value Limits:** First argument must be in `-99..=99`.
*   **Mode Limits:** Second argument must be `0` or `1`.
*   **Trailing Data:** The C source (`strtol`) checks `*end == '\0'`. This implies no trailing non-whitespace characters are allowed. Leading whitespace is implicitly rejected by the manual check `*text != '+' && *text != '-' && (*text < '0' || *text > '9')` in C, meaning inputs like `" 123"` are invalid.
*   **EOF/Empty Args:** If `argv` count is not 3, or if parsing fails (including empty strings), the program prints `invalid\n`.

**Output and Exit Status:**
*   **Success Path:** Prints `<result>\n` to stdout. Exit status 0.
*   **Invalid Input Path:** Prints `invalid\n` to stdout. Exit status 0.
*   **Helper None Path:** If `str_strncpy_truncation` returns `None`, `main` prints `invalid\n`. Exit status 0.

**Mode 1 Repair:**
*   The C code for Mode 1 uses `strncpy(label, "READY", 3)`. Since the buffer `label` is exactly size 3, and the source "READY" is length 5, `strncpy` writes 3 bytes (`'R', 'E', 'A'`) and does *not* null-terminate. The subsequent `strlen(label)` exhibits Undefined Behavior because there is no terminator.
*   **Repaired Behavior:** The contract mandates that Mode 1 returns `value + 3`. This corresponds to the logical length of the prefix "REA" (or more accurately, the number of bytes copied into the fixed-size buffer). We treat the result as defined: offset is 3.

## Step-by-step implementation

1.  **Implement `str_strncpy_truncation`**:
    *   **Validation:**
        *   Check if `mode` is `0` or `1`. If not, return `None`.
        *   Check if `value` is in `-99..=99`. If not, return `None`.
    *   **Computation:**
        *   Determine the offset based on `mode`:
            *   If `mode == 0`, offset is 2 (corresponding to `"OK"`).
            *   If `mode == 1`, offset is 3 (corresponding to `"READY"` truncated to buffer size 3).
        *   Calculate result: `value + offset`.
    *   **Return:** Return `Some(result)`.
    *   *Note:* The contract simplifies the C logic. We do not need to actually allocate or copy strings. We just use the integer lengths derived from the logical prefixes defined in the C source comments and code.

2.  **Implement `main`**:
    *   Access command-line arguments via `std::env::args()`.
    *   Check if `args().len()` is exactly 3. If not, print `invalid\n` and exit 0.
    *   Get `arg1` (index 1) and `arg2` (index 2).
    *   **Parse Value:**
        *   Convert `arg1` to a signed integer (`i32`).
        *   Validation: Must be a valid base-10 integer within `-99..=99`.
        *   The C source rejects inputs starting with characters other than `+`, `-`, or `0-9`. It also rejects trailing non-nulls via `strtol` end pointer check.
        *   Rust equivalent: Try parsing the string as `i32` using `str::parse::<i32>()`. If it fails (parse error), input is invalid.
        *   After successful parse, check bounds `-99..=99`. If out of bounds, input is invalid.
    *   **Parse Mode:**
        *   Convert `arg2` to an unsigned integer (`u8`).
        *   Validation: Must be a valid base-10 integer.
        *   After successful parse, check if it is `0` or `1`. If not, input is invalid.
    *   **Dispatch:**
        *   If either parsing fails bounds checks, print `invalid\n` and exit 0.
        *   Call `str_strncpy_truncation(value, mode)`.
        *   Match on the result:
            *   `Some(v)` -> Print `{v}\n`.
            *   `None` -> Print `invalid\n`.
    *   Exit with status 0.

3.  **Refinement of Parsing Logic (matching C `parse_arg`)**:
    *   The C function `parse_arg` checks the first character specifically: `if (*text != '+' && *text != '-' && (*text < '0' || *text > '9'))`. This explicitly rejects empty strings and strings starting with other chars.
    *   Rust's `str::parse::<i32>()` handles optional signs and digit validation. It returns an error for invalid formats (including empty strings).
    *   Crucially, the C code uses `strtol(text, &end, 10)` and checks `*end != '\0'`. This rejects trailing characters. Rust's `str::parse::<i32>()` also requires the entire string to be a valid integer, rejecting trailing non-digits (except whitespace which is stripped by default? No, `from_str` does not strip whitespace).
    *   **Important:** `i32::from_str` does *not* allow leading/trailing whitespace. It expects the whole string to be the number. This aligns with the C behavior where any trailing non-null character causes failure, and the initial char check prevents leading whitespace issues (though `strtol` would skip whitespace, the explicit check in `parse_arg` prevents it). To strictly match the C behavior of rejecting *leading whitespace*, we must ensure our parser rejects strings with leading spaces.
    *   Since `i32::from_str(" 123")` returns `Err`, this is naturally handled.
    *   However, `strtol` in C skips leading whitespace. The custom `parse_arg` explicitly prevents this by checking the first char. Therefore, our Rust parser must also treat leading whitespace as invalid. `i32::from_str` does exactly this.

## Rust ownership and safety decisions

*   **Inputs:** `value` is `i32`, `mode` is `u8`. These are primitive types, passed by value. No ownership issues.
*   **Output:** `Option<i32>`. The caller owns the `i32` if it exists.
*   **No Pointers/Allocations:** The translation avoids C pointers (`char *word`, `char label[3]`) and manual memory management. The logic is reduced to arithmetic constants (2 and 3) derived from the logical length of the prefixes used in C.
*   **Bounds Checking:**
    *   Rust performs automatic bounds checking on array slices if we were using them, but here we use primitives.
    *   We manually enforce `value` in `-99..=99`.
    *   We manually enforce `mode` in `[0, 1]`.
*   **Overflow:**
    *   The operation is `value + offset`.
    *   Max value: `99 + 3 = 102`. Fits in `i32`.
    *   Min value: `-99 + 2 = -97`. Fits in `i32`.
    *   No overflow risk given the constrained input domain. Standard addition is safe.
*   **Invalid State Representation:**
    *   `None` represents invalid inputs or out-of-bounds modes/values as per contract.

## Boundary cases and verification

| Input (Value Mode) | Expected Output | Branch/Invariant Exercised |
| :--- | :--- | :--- |
| `0 0` | `2` | Mode 0, value 0, minimal offset. |
| `99 1` | `102` | Max valid value, Mode 1, max possible result. |
| `-99 0` | `-97` | Min valid value, Mode 0, min possible result. |
| `100 0` | `invalid` | Value exceeds upper bound (99). |
| `-100 0` | `invalid` | Value below lower bound (-99). |
| `50 2` | `invalid` | Mode out of bounds (must be 0 or 1). |
| `50 -1` | `invalid` | Mode negative (parsed as large u8 or rejected depending on parse logic, but contract says mode must be 0 or 1. If argv[2] is "-1", `u8::from_str` fails, returning `None` effectively via parsing error). |
| `abc 0` | `invalid` | Value not a valid integer. |
| `50 xyz` | `invalid` | Mode not a valid integer. |
| `50` | `invalid` | Missing second argument (argc != 3). |
| `50 0 1` | `invalid` | Extra argument (argc != 3). |
| ` 50 0` | `invalid` | Leading space in value parsed as invalid by `i32::from_str`. |
| `50 0 ` | `invalid` | Trailing space in mode parsed as invalid by `u8::from_str`. |

**Verification Properties:**
1.  **Contract Compliance:** The public helper rejects any `mode` not in `[0, 1]` and any `value` not in `-99..=99` with `None`.
2.  **Mode Mapping:** Mode 0 adds 2; Mode 1 adds 3.
3.  **CLI Formatting:** Outputs are strictly `<int>\n` or `invalid\n`. No stderr output. Exit code is always 0.
4.  **Undefined Behavior Repair:** Mode 1 in C was UB due to missing terminator. The Rust implementation defines it as `value + 3`, adhering to the contract's "repaired behavior".
