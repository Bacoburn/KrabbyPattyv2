## Rust interface

*   **Public Function**:
    ```rust
    pub fn uninit_array_slot(value: i32, mode: u8) -> Option<i32>
    ```
*   **Entry Point**: `main` must parse CLI args and call `uninit_array_slot`.
*   **Responsibilities**:
    *   **Parsing**: `main` handles command-line argument parsing (exactly two arguments, base-10 integers).
    *   **Computation**: `uninit_array_slot` implements the logic for Modes 0 and 1.
    *   **Output**: `main` prints the result (`Some` value or "invalid").
    *   **Synchronization**: None required (single-threaded).

## Observable behavior

*   **Input**:
    *   Exactly two command-line arguments: `VALUE` and `MODE`.
    *   `VALUE`: Base-10 integer with optional leading `+` or `-`. Range must be `[-99, 99]`.
    *   `MODE`: Base-10 integer. Range must be `[0, 1]`.
    *   No whitespace between sign and digits.
    *   Any trailing characters in the argument strings (except `\0`) make parsing fail.
*   **Validation Failure**:
    *   If `argc != 3`, or if either argument fails numeric parsing/range checks:
        *   Print `invalid` to stdout followed by a newline.
        *   Exit with status code `0`.
        *   stderr remains empty.
*   **Successful Computation**:
    *   **Mode 0**: Returns `Some(value + 9)`. Prints the integer result on its own line.
    *   **Mode 1**: Contract requires returning `None` (represents "unfilled slot"). Prints `invalid` on its own line. Exit status `0`.
*   **Exit Status**: Always `0`.

## Step-by-step implementation

1.  **Implement `uninit_array_slot`**:
    *   Check `value` bounds: if `value < -99` or `value > 99`, return `None`.
    *   Check `mode` bounds: if `mode != 0` and `mode != 1`, return `None`.
    *   Create an array of `Option<i32>` with length 3.
    *   Initialize the array such that every slot is `Some` or `None`. To satisfy "initialize every array element before indexing," explicitly set all indices:
        *   Index 0: `Some(value + 9)` (since mode 0 reads this).
        *   Index 1: `None` (represents the uninitialized slot in C, repaired as undefined behavior in Rust).
        *   Index 2: `Some(0)` (matches C logic `readings[2] = 0`).
    *   If `mode == 0`, return `array[0]`.
    *   If `mode == 1`, return `None` explicitly (per contract repair), or access `array[1]` which is `None`. Note: Accessing `array[1]` is safe in Rust because the array is fully initialized to `Option<i32>`. The contract specifies returning `None` for mode 1.

2.  **Implement `main`**:
    *   Check `std::env::args()`. Ensure length is exactly 3 (program name + 2 args). If not, print `invalid\n` and exit(0).
    *   Extract `argv[1]` and `argv[2]`.
    *   Parse `VALUE`:
        *   Use `str::parse::<i32>()`? No, because `strtol` in C handles specific edge cases like empty string or non-digit prefix check. However, `i32::from_str_radix` is safer. But we must mimic the C behavior of rejecting non-parsable prefixes.
        *   Better: Use a helper function or manual parsing to match C's strictness. The C code checks if the first char is not `+`, `-`, or digit, and rejects trailing chars.
        *   Rust approach: Try `s.parse::<i32>()`. If it succeeds, check if the remaining string is empty? No, `parse` ignores trailing whitespace but accepts valid ints. We need to ensure the *entire* string was consumed by a strict parser.
        *   Use `str::parse::<i32>().ok()`? This fails on invalid chars. But does it fail on `"12x"`? Yes. Does it accept `"+12"`? Yes. Does it accept `"09"`? Yes.
        *   Wait, the C code uses `strtol` and checks `*end != '\0'`. So `"12 "` (with space) fails in C? No, `strtol` stops at space, `end` points to space, `*end != '\0'` is true, so it returns 0 (failure). So trailing whitespace or characters cause failure.
        *   In Rust, we must verify the entire string was parsed. Use a helper:
            ```rust
            fn parse_strict(s: &str) -> Option<i32> {
                let trimmed = s.trim_matches(|c: char| c.is_ascii_digit() || c == '+' || c == '-' ); // Wait, C allows mixed signs? No.
                // Actually C checks first char.
            }
            ```
        *   Simpler: Use `s.parse::<i32>().ok()` and then verify that the input string consists entirely of digits (optional sign at start). But `parse` handles signs. We need to check if parsing consumed the whole string.
        *   Correct logic: Check if `s.parse::<i32>().is_ok()` AND there are no invalid trailing characters. Actually, standard `str::parse` does not allow trailing non-whitespace. It fails on `"12a"`. It succeeds on `" 12 "`? No, it strips whitespace. The C code does *not* strip whitespace.
        *   Therefore: Implement a manual parser or use `s.bytes().all(...)` check.
        *   Let's write a helper `parse_int(text: &str, min: i32, max: i32) -> Option<i32>`.
            1. If text is empty, return `None`.
            2. Check first char: if not `+`, `-`, or `'0'..'9'`, return `None`.
            3. Parse using `i32::from_str_radix`? No, `from_str_radix` doesn't handle signs well for base 10 in all versions (it does, but let's stick to standard).
            4. Use `text.parse::<i32>().ok()`? This accepts leading whitespace? No, `str::parse` trims whitespace by default? **Correction**: `FromStr` for `i32` does *not* trim whitespace in recent Rust? Actually, it often does. We need to be careful.
            5. Safest match to C:
               ```rust
               if text.is_empty() { return None; }
               let first = text.as_bytes()[0];
               if !(first == b'+' || first == b'-' || (first >= b'0' && first <= b'9')) {
                   return None;
               }
               match i32::from_str_radix(text, 10) {
                   Ok(v) => if v >= min && v <= max { Some(v) } else { None },
                   Err(_) => None,
               }
               ```
               Wait, `from_str_radix` with base 10 does not accept leading signs? It does. But it might be stricter or looser on internal whitespace? `i32::from_str_radix` rejects `"1 2"`. C's `strtol` also rejects `"1 2"` because `end` would point to space, not `\0`.
               However, `from_str_radix` does *not* accept leading/trailing whitespace. This matches the C requirement that *no* trailing characters are allowed (including whitespace).
               So: Use `i32::from_str_radix(text, 10)`. Check range.

    *   Parse `MODE`: Similar helper, min 0, max 1. Check if result is `0` or `1`. Note: `u8` in signature implies we cast the parsed `i32` to `u8` only if valid.

    *   Call `uninit_array_slot(value, mode)`.
    *   Match on result:
        *   `Some(val)` -> `println!("{}", val)`
        *   `None` -> `println!("invalid")`
    *   Exit with code 0.

## Rust ownership and safety decisions

*   **Array Initialization**: The C code leaves `readings[1]` uninitialized (undefined behavior). In Rust, we must use a type that represents "empty" or "uninitialized" logically without UB. `Option<i32>` is the correct choice. We initialize all 3 slots to prevent the compiler from complaining about unused/unused potential reads and to explicitly model the state.
*   **Bounds Checking**: `uninit_array_slot` takes `i32` and `u8`. The internal array access `readings[mode]` is safe because we only access valid indices 0, 1, or 2 when mode is 0 or 1. We check mode bounds first.
*   **Signed Conversion**: `parse_arg` in C returns 1/0 for success/failure. In Rust, return `Option<i32>`. If parsing fails or range check fails, return `None`.
*   **Input Validation**: The manual parsing logic must strictly reject leading non-sign/non-digit characters and any trailing characters (including whitespace). `i32::from_str_radix` is suitable as it does not trim whitespace.
*   **Safety Types**: Use `String` for CLI args conversion if needed, but `&str` from `OsStr` is preferred. Use `std::env::args_os()` and convert to UTF-8 strings. If conversion fails, treat as invalid.

## Boundary cases and verification

*   **Valid Mode 0**:
    *   Input: `10 0` -> Output: `19` (10+9).
    *   Input: `-99 0` -> Output: `-90`.
    *   Input: `99 0` -> Output: `108`.
*   **Valid Mode 1**:
    *   Input: `50 1` -> Output: `invalid` (per contract repair of UB).
*   **Invalid Value**:
    *   Input: `100 0` -> Output: `invalid`.
    *   Input: `-100 0` -> Output: `invalid`.
    *   Input: `abc 0` -> Output: `invalid`.
    *   Input: `10 2` -> Output: `invalid` (mode out of range).
*   **Empty/Missing Args**:
    *   Input: `10` (only one arg) -> Output: `invalid`.
    *   Input: `` (no args) -> Output: `invalid`.
*   **Trailing Characters**:
    *   Input: `10 0x` -> Output: `invalid`.
    *   Input: `10 0 ` (trailing space in mode) -> Output: `invalid` (C `strtol` stops at space, checks `\0`, fails. Rust `from_str_radix` will fail or we must ensure strictness. `from_str_radix("0 ", 10)` returns error? Yes, it expects valid radix digits. Space is not digit. So it fails. This matches C behavior).
*   **Sign Handling**:
    *   Input: `+5 0` -> Output: `14`.
    *   Input: `-5 0` -> Output: `4`.
    *   Input: `+-5 0` -> Output: `invalid` (first char is `+`, next is `-` which is not digit, but parsing might succeed? No, `from_str_radix` handles signs. `+"-5"` fails to parse as int? It likely returns error because it sees invalid chars after the sign. Let's verify: `"-5".parse()` works. `"+-5".parse()` fails in Rust? Yes. In C, `strtol` sees `+`, then `-` as start of number? No, `strtol` expects digits after sign. It stops at `-`. `end` points to `-`. `*end != '\0'` is true. Fails. So both fail. Correct.)
