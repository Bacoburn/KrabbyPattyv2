## Rust interface

The public API is a single function at the crate root.

```rust
pub fn str_compare_unterminated(value: i32, mode: u8) -> Option<i32>
```

**Callers:**
- `main` (in `src/main.rs`) calls `str_compare_unterminated` after parsing CLI args.
- The verifier/proof harness (Kani) calls `str_compare_unterminated` directly with arbitrary `i32` and `u8`.

**Responsibility Split:**
1.  **Parsing**: Handled in `main` by converting `argv[1]` to `value` (`i32`) and `argv[2]` to `mode` (`u8`). Must validate range `-99..=99` for value and `[0, 1]` for mode.
2.  **Computation**: Handled inside `str_compare_unterminated`. No external crates or heavy allocation. Pure arithmetic and byte comparison logic.
3.  **Synchronization**: None required (single-threaded logic).
4.  **Output**: Handled in `main`. If `None`, print `"invalid\n"`. If `Some(v)`, print `{v}\n`.

## Observable behavior

**Input Consumption:**
-   Reads exactly two command-line arguments from `argv[1]` and `argv[2]`.
-   **Format**: Base-10 integer strings. Optional leading `+` or `-`. No whitespace allowed within the number.
-   **Parsing Limits**:
    -   Argument 1 (`value`): Must be in range `[-99, 99]`.
    -   Argument 2 (`mode`): Must be `0` or `1`.
    -   Invalid characters, trailing non-null data (parsed as empty string terminator by Rust's `parse` if not handled carefully, but contract implies strict C-like parsing), or out-of-range values result in rejection.

**Output & Exit Status:**
-   **Success Path**: Prints the integer result followed by `\n`. Exit status `0`. Stderr is empty.
-   **Rejection Path** (CLI parse failure OR helper returns `None`): Prints `"invalid\n"`. Exit status `0`. Stderr is empty.

**Helper Logic (`str_compare_unterminated`):**
-   **Pre-checks**: If `value` not in `-99..=99` OR `mode` not `0` or `1`, return `None`.
-   **Mode 0**:
    -   Key bytes: `['I', 'D', ('0' + abs(value) % 10), '\0']`.
    -   Tag bytes: `['I', 'D', '\0']`.
    -   Comparison: `strcmp` equivalent. Since Tag is a prefix of Key and ends at `\0`, they do **not** match (lengths differ, or specifically `strcmp` returns non-zero because `'\0' != key[2]`).
    -   Wait, `strcmp` compares until null. `tag` is `'I','D','\0'`. `key` is `'I','D', digit, '\0'`.
        -   Index 0: 'I' == 'I'.
        -   Index 1: 'D' == 'D'.
        -   Index 2: `tag[2]` ('\0') vs `key[2]` (digit).
        -   If digit is not '\0' (which it never is for valid inputs), they differ. `strcmp` returns non-zero.
    -   Result: `value == 0 ? value : 0`. Since `strcmp != 0`, result is `0`.
    -   **Correction**: The C code says `return strcmp(tag, key) == 0 ? value : 0;`. In Mode 0, `tag` has length 3 (2 chars + null). `key` has length 4. `strcmp` checks index 2: `\0` vs `digit`. They are unequal. Result `0`.
-   **Mode 1**:
    -   Key bytes: `['I', 'D', ('0' + abs(value) % 10), '\0']`.
    -   Tag bytes: `['I', 'D', ('0' + abs(value) % 10)]`. **Note**: No terminating NUL byte. This creates the "unterminated" scenario.
    -   C Behavior (Undefined): `strcmp` reads past end of `tag`.
    -   **Repaired Rust Behavior**: The contract states: *"Use the repaired Rust behavior above for C mode 1, which has undefined behavior."* It also says: *"Mode 1 compares all three tag bytes against the three-byte key and returns the original input on a match. The mode 1 tag equals the key."*
    -   This implies we compare the **payloads** (first 3 bytes). Since `tag[0..3] == key[0..3]`, it is a "match".
    -   Result: Returns `Some(value)`.

## Step-by-step implementation

1.  **Implement `str_compare_unterminated`**:
    -   **Input Validation**:
        -   Check if `value < -99 || value > 99`. If true, return `None`.
        -   Check if `mode != 0 && mode != 1`. If true, return `None`.
    -   **Compute Absolute Digit**:
        -   Calculate `abs_val = value.abs()`.
        -   Calculate `digit_byte = (b'0' + (abs_val % 10))` as a `u8` or `char`.
    -   **Mode 0 Logic**:
        -   Return `Some(0)`. (Derived from C `strcmp` result being non-zero, so ternary operator picks `0`).
    -   **Mode 1 Logic**:
        -   The contract mandates: *"returns the original input on a match. The mode 1 tag equals the key."*
        -   Since we only have `value`, and we constructed the key based on `value`, they always "match" structurally in this repaired model.
        -   Return `Some(value)`.

2.  **Implement `main`**:
    -   Access `std::env::args()`.
    -   Check if `args.len() != 3`. If so, print `"invalid\n"` and exit `0`.
    -   Parse `args[1]` as `i32`:
        -   Use `.parse::<i32>()`.
        -   Note: Standard Rust parsing allows leading signs. It rejects invalid chars by returning `Err`. It does not allow trailing characters (e.g., "12a" fails). This matches the C requirement implicitly if we verify bounds separately.
    -   Parse `args[2]` as `u8`:
        -   Use `.parse::<u8>()`.
    -   **Validation**:
        -   If parsing fails for either, print `"invalid\n"` and exit `0`.
        -   Check if parsed `value` is outside `-99..=99`. If so, print `"invalid\n"` and exit `0`.
        -   Check if parsed `mode` is outside `0..=1`. If so, print `"invalid\n"` and exit `0`.
    -   **Execution**:
        -   Call `str_compare_unterminated(value, mode)`.
    -   **Output**:
        -   If `Some(result)`, print `{result}\n`.
        -   If `None`, print `"invalid\n"`.

## Rust ownership and safety decisions

-   **Pointers/Allocations**: C uses stack arrays `key[4]` and `tag[3]`. Rust implementation does not need explicit byte buffers if we implement the logic via arithmetic as derived above. This eliminates buffer overflow risks associated with `strcmp` on unterminated strings in Mode 1.
-   **Ownership**: All types (`i32`, `u8`) are `Copy`. No heap allocation or complex lifetime management required for the helper.
-   **Safe Types**:
    -   Use `std::env::args()` which returns an iterator of `String`.
    -   Use `str::parse()` for robust, safe parsing that handles signs and rejects trailing garbage natively.
-   **Bounds/Conversions**:
    -   `value.abs()` on `i32::MIN` overflows in standard library. However, the pre-check restricts `value` to `-99..=99`. `abs()` is safe here.
    -   `mode` is `u8`. Accessing index 0 or 1 is always safe given the validation `mode != 0 && mode != 1` check.

## Boundary cases and verification

-   **Mode 0, Value 5**:
    -   Key: `['I', 'D', '5', '\0']`. Tag: `['I', 'D', '\0']`.
    -   Rust: Returns `Some(0)`.
    -   C: `strcmp` returns non-zero. Ternary returns `0`.
    -   Match: Yes.
-   **Mode 1, Value 5**:
    -   Key: `['I', 'D', '5', '\0']`. Tag: `['I', 'D', '5']`.
    -   Rust: Returns `Some(5)`.
    -   C: Undefined Behavior (reads past tag). Contract repairs this to return original input.
-   **Value 99, Mode 1**:
    -   Digit byte: `'0' + 9 = '9'`.
    -   Returns `Some(99)`.
-   **Value -99, Mode 1**:
    -   Abs is 99. Digit byte: `'9'`.
    -   Returns `Some(-99)`.
-   **Value 0, Mode 0**:
    -   Digit byte: `'0' + 0 = '0'`.
    -   Key: `['I', 'D', '0', '\0']`. Tag: `['I', 'D', '\0']`.
    -   Returns `Some(0)`.
-   **Invalid Mode 2**:
    -   Helper pre-check fails. Returns `None`. CLI prints `"invalid"`.
-   **Value 100**:
    -   CLI check fails (`>99`). Prints `"invalid"`.
-   **Helper Pre-checks (Verifier)**:
    -   Kani will call helper with `mode=255`, `value=-100`. Must return `None` immediately without computing digits.
-   **Empty Trailing Data**:
    -   Rust `parse` fails on "10a", matching C `strtol` behavior where `end != '\0'` (though C checks `*end == '\0'`, effectively rejecting trailing chars).
