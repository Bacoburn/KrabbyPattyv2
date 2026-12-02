## Rust interface

The crate root must expose exactly one public helper:

```rust
pub fn oob_grid_cell(value: i32, mode: u8) -> Option<i32>
```

**Call Sites:**
*   **`main` (or entry point):** Calls `oob_grid_cell` after parsing CLI arguments.
*   **Kani/Harness:** Calls `oob_grid_cell` directly with arbitrary `i32` and `u8` inputs to verify the logical behavior across the entire domain, not just valid CLI ranges.

**Responsibility Breakdown:**
1.  **Parsing/Validation:** Handled by `main`. It must enforce `argc == 3`, base-10 numeric format, sign handling, and range checks (`value \in [-99, 99]`, `mode \in {0, 1}`).
2.  **Computation:** Handled entirely by `oob_grid_cell`.
3.  **Synchronization:** None required (single-threaded logic).
4.  **Output:** Handled by `main`. Prints the result or "invalid".

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments from `argv[1]` and `argv[2]`.
*   **Format:** Base-10 integers with an optional leading `+` or `-`. No internal whitespace.
*   **Parsing Logic:** Equivalent to C's `strtol` followed by end-pointer and range checks.
    *   Invalid characters (other than leading sign/digits) result in rejection.
    *   Trailing data (non-null terminator) results in rejection.
    *   Range limits: `value` must be `-99..=99`; `mode` must be `0` or `1`.

**Exit Status & Streams:**
*   **Success:** Exit status `0`.
*   **Stdout:**
    *   If arguments are valid and computation succeeds: The integer result in base-10 followed by `\n`.
    *   If arguments are invalid OR `oob_grid_cell` returns `None`: The string `"invalid"` followed by `\n`.
*   **Stderr:** Always empty.

**Specific Path Behaviors:**
1.  **Mode 0 (Valid):**
    *   Input: `value \in [-99, 99]`, `mode = 0`.
    *   Logic: `row = abs(value) % 2`, `col = abs(value) % 3`. Access `grid[row][col]`.
    *   Result: Always `Some(i32)` because `abs(value) % 2` is `0` or `1` (valid rows for 2-row grid) and `abs(value) % 3` is `0, 1, 2` (valid cols for 3-col row).
2.  **Mode 1 (Repaired UB):**
    *   Input: `value \in [-99, 99]`, `mode = 1`.
    *   Logic: `col = 3`. In C, this is Out-of-Bounds (UB). In Rust, safe indexing must prevent this.
    *   Result: `None` because index `3` is out of bounds for rows of length `3`. Main prints `"invalid"`.
3.  **Invalid Input:**
    *   Non-numeric strings, out-of-range values, wrong argument count.
    *   Result: Prints `"invalid"`.

## Step-by-step implementation

### 1. Implement `oob_grid_cell`

1.  **Validation:** Check if `mode != 0` and `mode != 1`. Return `None` immediately. (Note: The contract requires rejecting modes other than 0/1, but the C code only defines mode 0/1 behavior logic. The prompt says "reject values outside -99..=99 and modes other than 0 or 1 with None". This validation technically belongs in `main` for CLI, but the helper must also return `None` if called with invalid mode to satisfy Kani's universal quantification. *Correction*: The contract says "Inside the helper, reject ... modes other than 0 or 1 with None". So do it here.)
2.  **Validation:** Check if `value < -99 || value > 99`. Return `None`.
3.  **Compute Row/Col:**
    *   Calculate `abs_value = value.abs()` (using `i32::abs`, which is safe since `-99` fits in i32).
    *   `row = abs_value % 2`.
    *   If `mode == 0`: `col = abs_value % 3`.
    *   If `mode == 1`: `col = 3`.
4.  **Grid Access:**
    *   Define `grid: [[i32; 3]; 2]` as `[[10, 11, 12], [13, 14, 15]]`.
    *   Attempt to get the row: `let row_slice = grid.get(row);`
    *   If `row_slice.is_none()`, return `None`. (Mathematically impossible given mod 2, but required by "checked indexing" instruction).
    *   Attempt to get the element: `let val = row_slice.unwrap().get(col);`
    *   If `val.is_none()`, return `None`. (This captures Mode 1 UB repair).
5.  **Return:** Return `Some(*val.unwrap())`.

### 2. Implement `main`

1.  **Argument Check:** Check `std::env::args().count() != 3`. If true, print `"invalid"` to stdout and exit with code `0`.
2.  **Parse Value:**
    *   Get `argv[1]`. Try parsing as `i32` using `str::parse::<i32>()`.
    *   Check if the parse was successful. If not, print `"invalid"` and exit 0.
    *   Check range: `if value < -99 || value > 99`, print `"invalid"` and exit 0.
3.  **Parse Mode:**
    *   Get `argv[2]`. Try parsing as `u8` using `str::parse::<u8>()`.
    *   Check if parse was successful. If not, print `"invalid"` and exit 0.
    *   Check range: `if mode != 0 && mode != 1`, print `"invalid"` and exit 0.
4.  **Compute:** Call `oob_grid_cell(value, mode)`.
5.  **Output:**
    *   If `Some(result)`, print `result` to stdout.
    *   If `None`, print `"invalid"` to stdout.
6.  **Exit:** Return `0` (or `process::exit(0)`).

## Rust ownership and safety decisions

*   **Grid Storage:** Use a stack-allocated array `[[i32; 3]; 2]`. No heap allocation needed. It is constant and can be defined locally or as `static`.
*   **Indexing Safety:**
    *   C uses raw array indexing `grid[row][column]`, which is UB if out of bounds.
    *   Rust must use `.get()` (returning `Option`) to ensure safe access.
    *   The "repaired behavior" for Mode 1 (UB in C) is defined as returning `None` from the helper, which leads to printing `"invalid"`.
*   **Integer Arithmetic:**
    *   `abs(value)`: Safe for `-99..=99`. `i32::abs` panics on `MIN`, but our inputs are clamped before this step.
    *   Modulo operations `% 2` and `% 3` are safe (divisor is non-zero).
*   **Parsing:**
    *   Use `str::parse()` which handles signs and digit validation internally, but returns a `Result`. We must explicitly check the range limits (`-99..=99`) because standard parse does not enforce this domain constraint.
    *   Note: C's `parse_arg` checks for non-digit characters before parsing to reject things like `12a`. Rust's `parse()` will fail on `12a` anyway, but we must ensure we don't accept partial parses if any exist (standard `parse` requires full consumption).

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0, Positive Value:**
    *   Input: `"50 0"`
    *   Trace: `abs(50)=50`. `row=50%2=0`. `col=50%3=2`. `grid[0][2]=12`.
    *   Output: `12\n`
2.  **Valid Mode 0, Negative Value:**
    *   Input: `"-50 0"`
    *   Trace: `abs(-50)=50`. Same as above.
    *   Output: `12\n`
3.  **Valid Mode 0, Zero:**
    *   Input: `"0 0"`
    *   Trace: `abs(0)=0`. `row=0`, `col=0`. `grid[0][0]=10`.
    *   Output: `10\n`
4.  **Invalid Mode 1 (UB Repair):**
    *   Input: `"50 1"`
    *   Trace: `col=3`. `get(3)` returns `None`.
    *   Output: `invalid\n`
5.  **Out of Range Value:**
    *   Input: `"100 0"`
    *   Trace: Fails CLI range check or Helper range check.
    *   Output: `invalid\n`
6.  **Invalid Mode:**
    *   Input: `"50 2"`
    *   Trace: Fails CLI mode check or Helper mode check.
    *   Output: `invalid\n`
7.  **Non-numeric Argument:**
    *   Input: `"abc 0"`
    *   Trace: Parse fails.
    *   Output: `invalid\n`
8.  **Kani Edge Case (Direct Helper Call):**
    *   Input: `value = i32::MIN`, `mode = 0`.
    *   Trace: Helper checks range `-99..=99` first. Returns `None`.
    *   Output: `None` (if called directly) or `invalid` (if through CLI, though CLI can't pass this).

**Verification Properties:**
*   Mode 1 always results in `None` from the helper, regardless of value.
*   Mode 0 with valid range always produces a value present in the grid.
*   No panics occur for any valid CLI input.
*   Stderr remains empty on all paths.
