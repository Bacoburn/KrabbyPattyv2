## Rust interface

- **Public Type**: None required beyond standard primitives.
- **Public Function Signature**:
  ```rust
  pub fn null_string_argument(value: i32, mode: u8) -> Option<i32>
  ```
- **Caller Responsibilities**:
  - `main` (or CLI entry point) is responsible for:
    1. Parsing command-line arguments (`VALUE MODE`).
    2. Validating ranges outside the scope of the helper (though the contract says the helper rejects them, the CLI contract specifies printing "invalid" for *any* invalid argument, including parse failures).
    3. Calling `null_string_argument`.
    4. Formatting output: if `Some(result)`, print `{result}\n`; if `None`, print `invalid\n`.
    5. Exit status 0 in all cases. Empty stderr.
- **Helper Responsibility**:
  - `null_string_argument` must reject `value` outside `-99..=99` and `mode` not in `[0, 1]` by returning `None`.
  - Implement the logic described below.

## Observable behavior

- **Input Consumption**:
  - Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
  - Both are expected to be base-10 integers with an optional leading `+` or `-`.
  - No whitespace is allowed in the argument strings (strictly checked by `parse_arg` equivalent).
  - If `argc != 3`, output `invalid\n` and exit 0.
  - If either argument fails parsing (non-digit characters after optional sign, empty string, trailing non-null bytes), output `invalid\n` and exit 0.
  - If the parsed integers are outside their respective limits (`-99..=99` for value, `0..=1` for mode), the CLI still treats this as valid *input to the helper*, but the helper will return `None`. The contract states: "reject values outside ... with `None` ... Print `invalid` ... for invalid arguments or `None`." Therefore, if the helper returns `None`, print `invalid\n`.
- **Computation**:
  - **Mode 0**:
    - Label is `"reading"`.
    - If `value < 0`, pointer advances past first char (`'r'`), so string becomes `"eading"`. Length is 5.
    - Else, string is `"reading"`. Length is 7.
    - Formula: `Some(7 - (value < 0).into())`. Note: `true` converts to 1, `false` to 0 in Rust via `.into()` on bool? No, better: `if value < 0 { Some(5) } else { Some(7) }`.
    - Wait, the contract says: `Mode 0 returns Some(7 - i32::from(value < 0))`.
      - If `value < 0`: `i32::from(true)` is 1. Result `6`. Let's check C logic.
      - C: `selected` points to `"reading"`. `strlen("reading")` is 7.
      - C branch: `if (value < 0 && selected != NULL) { ++selected; }`.
      - If `value < 0`, `selected` points to `"eading"`. `strlen("eading")` is 6.
      - So result should be 6.
      - Contract formula: `7 - i32::from(value < 0)`. If `value < 0` is true, `7 - 1 = 6`. Correct.
      - If `value >= 0`, `7 - 0 = 7`. Correct.
    - **Mode 1**:
      - `selected` is `NULL`.
      - C calls `strlen(NULL)` -> Undefined Behavior.
      - Contract requirement: Return `None`.
- **Output**:
  - Success (helper returns `Some`): `<i32_value>\n` to stdout.
  - Failure (helper returns `None` OR CLI parsing fails): `invalid\n` to stdout.
  - Exit status: Always 0.
  - Stderr: Always empty.

## Step-by-step implementation

1. **CLI Entry (`main`)**:
   - Check `env::args()`. Collect into a vector or iterator.
   - Ensure exactly 3 elements (program name + 2 args). If not, print `"invalid\n"` and return 0.
   - Extract `arg[1]` and `arg[2]`.

2. **Argument Parsing**:
   - Implement `parse_arg(text: &str) -> Option<i32>` for value and `parse_mode(text: &str) -> Option<u8>` for mode (or reuse a generic parser).
   - **Value Parser (`-99..=99`)**:
     - Check if text is empty. If so, return `None`.
     - Check first char: if not `+`, `-`, or digit (`'0'..'9'`), return `None`.
     - Use `i32::from_str_radix(text, 10)`.
       - *Correction*: `str::parse::<i32>()` handles optional signs automatically. However, we must ensure no trailing characters. `i32::from_str_radix` does not allow trailing whitespace but allows it if the text is just digits? No, `parse` requires the entire string to be valid.
       - Let's use `text.parse::<i32>()`.
       - If parse fails (`Err`), return `None`.
       - Check bounds: `-99 <= value <= 99`. If not, return `None`.
     - Return `Some(value)`.
   - **Mode Parser (`0..=1`)**:
     - Use `text.parse::<u8>()`.
     - If parse fails, return `None`.
     - Check bounds: `mode <= 1`. (Since it's unsigned, lower bound is 0).
     - Return `Some(mode)`.

3. **Helper Invocation (`null_string_argument`)**:
   - Input: `value: i32`, `mode: u8`.
   - **Validation**:
     - If `value < -99 || value > 99`, return `None`.
     - If `mode != 0 && mode != 1`, return `None`.
   - **Computation**:
     - If `mode == 1`: Return `None` (repaired UB).
     - If `mode == 0`:
       - If `value < 0`: Return `Some(6)`.
       - Else: Return `Some(7)`.
       - *Note*: The contract formula `Some(7 - i32::from(value < 0))` is equivalent. Use explicit logic for clarity or the formula directly.

4. **Output Formatting**:
   - In `main`:
     - Let `result = null_string_argument(parsed_value, parsed_mode)`.
     - If `result.is_some()`, print `{result.unwrap()}\n`.
     - Else, print `"invalid\n"`.
   - Exit with code 0.

## Rust ownership and safety decisions

- **Pointers/Borrows**: No raw pointers are exposed or used in the safe interface. The C `const char *` and pointer arithmetic (`++selected`) are encapsulated within `null_string_argument` using simple integer arithmetic or string slicing logic if emulating, but since the result is just an integer length derived from a constant string literal `"reading"`, we can hardcode the constants or use `b"eading".len()` etc.
  - However, to stay true to "carry the label as Option<&str>", we might structure it internally:
    ```rust
    let label = b"reading";
    let selected = if mode == 0 { Some(label.as_ptr()) } else { None };
    ```
    But since we return `Option<i32>` and don't expose the pointer, we can just compute the length directly.
- **Allocations**: No heap allocations needed for the core logic. `std::env::args()` allocates strings for arguments, which is standard.
- **Signed Conversions**:
  - `value` is `i32`. Comparison `value < 0` is safe.
  - `mode` is `u8`. Comparison `mode != 0 && mode != 1` is safe.
- **Bounds Checking**:
  - The helper explicitly checks `-99..=99` and `[0,1]`.
  - The CLI parser also checks these ranges before calling the helper (redundant but safe). The contract says "reject values ... with None", implying the helper should do it for verifier calls.

## Boundary cases and verification

- **Valid Inputs**:
  - `VALUE=50 MODE=0` -> `Some(7)` -> output `7`.
  - `VALUE=-50 MODE=0` -> `Some(6)` -> output `6`.
  - `VALUE=0 MODE=0` -> `Some(7)` -> output `7`.
  - `VALUE=99 MODE=0` -> `Some(7)` -> output `7`.
  - `VALUE=-99 MODE=0` -> `Some(6)` -> output `6`.
  - `VALUE=50 MODE=1` -> `None` -> output `invalid`.
- **Invalid Modes**:
  - `MODE=2` (if parsed as u8) -> Helper rejects -> `None` -> `invalid`.
  - `MODE=-1` (if parsed as i32 then cast?) -> CLI parser for u8 will reject negative sign usually, or if we use a different parser. The contract says mode is `u8`. `parse::<u8>()` on `"-1"` fails. So it returns `None` at CLI stage -> `invalid`.
- **Invalid Values**:
  - `VALUE=100 MODE=0` -> CLI parser rejects (out of range) -> `None` -> `invalid`.
  - `VALUE=-100 MODE=0` -> CLI parser rejects -> `None` -> `invalid`.
  - `VALUE=99 MODE=0` -> Helper accepts -> `Some(7)` -> `7`.
- **Edge Strings**:
  - `VALUE="+50" MODE="0"` -> Valid parse, value 50.
  - `VALUE="-50" MODE="1"` -> Valid parse, mode 1. Helper returns `None` -> `invalid`.
  - `VALUE="" MODE="0"` -> Parse fails -> `invalid`.
  - `VALUE="abc" MODE="0"` -> Parse fails -> `invalid`.
  - `VALUE="50 " MODE="0"` -> `parse::<i32>()` on `"50 "` fails (trailing space) -> `invalid`.
- **Contract Verification**:
  - Ensure `null_string_argument(-1, 0)` returns `Some(6)`.
  - Ensure `null_string_argument(0, 0)` returns `Some(7)`.
  - Ensure `null_string_argument(0, 1)` returns `None`.
  - Ensure `null_string_argument(100, 0)` returns `None` (out of bounds).
  - Ensure exit status is always 0.
