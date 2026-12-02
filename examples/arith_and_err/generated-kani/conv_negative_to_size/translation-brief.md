## Rust interface

**Public API (Crate Root):**
```rust
pub fn conv_negative_to_size(value: i32, mode: u8) -> Option<usize>
```

**CLI Entrypoint:**
- `main` in the binary crate.
- Parses exactly two arguments from `argv[1]` and `argv[2`.
- Calls `conv_negative_to_size`.
- Handles output formatting and exit codes.

**Division of Labor:**
1.  **Parsing & Validation (`main`)**: Argument count check, string-to-i32/u8 conversion, range validation (`-99..=99` for value, `0..=1` for mode).
2.  **Core Logic (`conv_negative_to_size`)**: Guard checks, mode branching, arithmetic, and safe conversion to `usize`.
3.  **Output (`main`)**: Formatting results based on the `Option<usize>` returned by the helper.

## Observable behavior

**Input Consumption:**
-   Expects exactly two command-line arguments (`argc == 3`).
-   Arguments are base-10 integers.
-   **Value Arg**: Must match regex `^[+-]?[0-9]+$` and parse to an integer in range `-99..=99`.
-   **Mode Arg**: Must match regex `^[+-]?[0-9]+$` and parse to an integer in range `0..=1`.
-   No whitespace is allowed inside the number strings. Trailing characters after the number are invalid (e.g., "123a" is invalid).

**Output:**
-   **Success (Valid inputs, Mode 0)**: Prints `<usize result>\n` to `stdout`. Exit status `0`.
-   **Invalid Inputs**: Prints `invalid\n` to `stdout`. Exit status `0`.
    -   Triggers on: Wrong arg count, parse failure, out-of-range value (`<-99` or `>99`), unsupported mode (`<0` or `>1`).
-   **Invalid Conversion (Valid inputs, Mode 1)**: Prints `invalid conversion\n` to `stdout`. Exit status `0`.
-   **Stderr**: Always empty.

**Exit Status:**
-   Always `0`, regardless of success, input error, or logical invalidity.

## Step-by-step implementation

### 1. Helper Implementation (`conv_negative_to_size`)

Implement `conv_negative_to_size(value: i32, mode: u8) -> Option<usize>` in the library crate.

1.  **Guard Check**:
    -   If `value < -99` or `value > 99`, return `None`.
    -   If `mode != 0` and `mode != 1`, return `None`.
2.  **Mode Branching**:
    -   **If `mode == 0`**:
        -   Compute `abs_value = value.abs()`. Note: `value.abs()` is safe because the guard ensures `value != i32::MIN`.
        -   Attempt to convert `abs_value` to `usize`: `usize::try_from(abs_value).ok()`.
        -   *Note*: On all modern platforms, `i32::MAX` fits in `usize`, so this usually succeeds, but the contract requires the explicit try-from.
    -   **If `mode == 1`**:
        -   Return `None` immediately (representing the "bug" or undefined behavior path from C where negative is cast to large size).

### 2. Main Function Implementation (`main`)

Implement `main` in the binary crate.

1.  **Argument Count Check**:
    -   If `std::env::args().len() != 3`, print `"invalid\n"` and exit(0).
2.  **Parsing Value**:
    -   Get `argv[1]`.
    -   Attempt to parse as `i32` using `str::parse::<i32>()`.
    -   *Constraint*: Must reject strings with leading zeros (except "0" itself if the C code allows it? C's `strtol` allows leading zeros for octal, but the regex check in `parse_arg` is specific: `*text != '+' && *text != '-' && (*text < '0' || *text > '9')`. Actually, C's `strtol` with base 10 handles leading zeros as part of the number. However, standard `i32::from_str` in Rust also handles them. The critical constraint is the range check `-99..=99`.
    -   If parsing fails or the resulting integer is outside `-99..=99`, print `"invalid\n"` and exit(0).
3.  **Parsing Mode**:
    -   Get `argv[2]`.
    -   Attempt to parse as `u8` using `str::parse::<u8>()`.
    -   If parsing fails or the result is not `0` or `1`, print `"invalid\n"` and exit(0).
4.  **Computation**:
    -   Call `let result = conv_negative_to_size(value, mode);`.
5.  **Output**:
    -   If `result.is_some()`:
        -   Print `{result.unwrap()}\n` to stdout.
    -   If `result.is_none()`:
        -   Check if this was a "valid input but bad mode" case vs "invalid input".
        -   Actually, the contract says: "For a valid argument pair whose helper returns None, print `invalid conversion`". Since we already validated inputs in steps 2 and 3 to ensure they are within range, any `None` returned here must be due to Mode 1.
        -   Print `"invalid conversion\n"` to stdout.
6.  **Exit**:
    -   Exit with status `0`.

## Rust ownership and safety decisions

**Types and Conversions:**
-   Use `i32` for `value` to match C's `int` and the guard range `-99..=99`.
-   Use `u8` for `mode` to match C's `u8` (or `int` constrained to 0/1).
-   Use `usize` for the return type.
-   **Unsigned Conversion**: The contract explicitly demands `usize::try_from(count).ok()`. This handles potential platform differences where `usize` might be smaller than `i32` (rare, but required by spec). Since `count` is `abs(value)` and `value` is max 99, this will always succeed on standard targets, but the API usage must remain.
-   **Abs Safety**: `value.abs()` is safe because `value` is guarded to be `>= -99`. `i32::MIN` (-2147483648) is not reachable, so no overflow occurs during negation.

**Memory and State:**
-   No heap allocations required.
-   No concurrency or synchronization needed.
-   String parsing relies on standard library `str::parse`.

## Boundary cases and verification

| Input (Value Mode) | Expected Output | Branch/Invariant Exercised |
| :--- | :--- | :--- |
| `-1 0` | `1\n` | Mode 0, small negative abs. |
| `-99 0` | `99\n` | Mode 0, min value bound. |
| `99 0` | `99\n` | Mode 0, max value bound. |
| `0 0` | `0\n` | Mode 0, zero case. |
| `-1 1` | `invalid conversion\n` | Mode 1 forced None. |
| `100 0` | `invalid\n` | Value out of range (>99). |
| `-100 0` | `invalid\n` | Value out of range (<-99). |
| `50 2` | `invalid\n` | Mode out of range. |
| `50 -1` | `invalid\n` | Mode out of range. |
| `abc 0` | `invalid\n` | Parse failure. |
| `50 xyz` | `invalid\n` | Parse failure. |
| `50.5 0` | `invalid\n` | Parse failure (float not int). |
| ` 50 0` | `invalid\n` | Whitespace in arg (str::parse fails). |
| `50 ` | `invalid\n` | Trailing whitespace/invalid char. |
| `+1 0` | `1\n` | Explicit positive sign. |
| `-0 0` | `0\n` | Negative zero (parses to 0, abs is 0). |
| `2147483647 0` | `invalid\n` | Large value outside -99..=99. |

**Verification Properties:**
-   The helper must return `None` for *any* `mode` other than 0 or 1, even if the value is valid.
-   The helper must return `None` for *any* `value` outside `-99..=99`, even if mode is 0.
-   On Mode 0, the result is strictly `abs(value)`.
-   On Mode 1, the result is always `None`.
