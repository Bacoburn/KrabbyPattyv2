## Rust interface

The crate root must expose the following signature:

```rust
pub fn fmt_pointer_value(value: i32, mode: u8) -> Option<i32>
```

`main` parses `VALUE MODE` from command-line arguments (indices 1 and 2 of `argv`). It calls `fmt_pointer_value`.
- If parsing fails or the function returns `None`, print `invalid\n` to stdout.
- If the function returns `Some(result)`, print `format!("{result}\n")` to stdout.

Parsing, validation, and output belong in `main`. The helper `fmt_pointer_value` contains only business logic and bounds checking. No synchronization or concurrency is required.

## Observable behavior

**Input Consumption:**
- Reads exactly two arguments from `std::env::args_os()` (or `argv`).
- Arguments are interpreted as UTF-8 strings. If conversion to bytes fails, treat as invalid.
- Both arguments must be base-10 integers with optional leading `+` or `-`.
- No whitespace allowed before or after the digits (strict parsing).
- `VALUE` range: `-99..=99`.
- `MODE` range: `0..=1`.

**Delimiters/Format:**
- Input: Plain integer string, e.g., `"42"`, `"-5"`, `"+0"`.
- Output: Single line containing the computed integer followed by `\n`, or `invalid\n`.

**Exit Status & Errors:**
- **Success (valid input):** Exit code 0. Stdout contains result + newline. Stderr is empty.
- **Invalid Input (parsing failure, out of bounds):** Exit code 0. Stdout contains `invalid` + newline. Stderr is empty.
- **Undefined Behavior Path (Mode 1):** The contract mandates a "repaired behavior". In C, `printf("%d\n", &value)` prints the pointer address (implementation-defined, often large hex or garbage). The contract implies this path should *not* crash but must be handled safely in Rust. Since `fmt_pointer_value` returns `Option<i32>`, and the contract says "Modes 0 and 1 return `Some(value - 5)`", we treat Mode 1 as valid in the Rust context, returning `Some(value - 5)`.
    - *Correction/Refinement:* The prompt states: "The verifier may call the helper directly... Modes 0 and 1 return `Some(value - 5)`." It also says "Use the contract's repaired behavior for mode 1, where the C source has undefined behavior." This implies that for Mode 1, instead of dereferencing a pointer incorrectly (which causes UB in C), we simply compute `value - 5`.
    - Therefore: Both Mode 0 and Mode 1 yield `Some(value - 5)`. The "pointer" aspect is abstracted away in the safe Rust signature.

**Constraints:**
- If `mode` is not 0 or 1, return `None`.
- If `value` is outside `-99..=99`, return `None`.

## Step-by-step implementation

1. **Entry Point (`main`)**:
   - Iterate `std::env::args()`. Expect exactly 3 items (program name + 2 args). If `len != 3`, print `invalid\n` and exit 0.
   - Parse `args[1]` as `VALUE`.
   - Parse `args[2]` as `MODE`.

2. **Argument Parsing Logic** (Replicating `parse_arg`):
   - Implement a helper or inline logic to parse a string slice into an `i32` with bounds checking.
   - Check first char: must be `+`, `-`, or `0-9`. If not, fail.
   - Use `i32::from_str_radix` or manual parsing. Note that standard `str::parse::<i32>()` might allow leading whitespace or fail on overflow differently than C's `strtol`.
   - *Strict Requirement:* "no whitespace". Manual iteration is safer to match the strict C behavior exactly, or use `str::trim().len()` check if input is guaranteed no spaces. The C code checks `*text != '+' && ...` then `strtol`. `strtol` stops at invalid chars.
   - To be precise: Check for valid start char. Then parse. Then ensure the entire string was consumed (no trailing non-null chars, which in Rust means the parser must consume the whole string).
   - **Bounds Check:**
     - `VALUE`: Must be within `-99..=99`.
     - `MODE`: Must be within `0..=1` (fits in `u8`).

3. **Helper Call**:
   - Call `fmt_pointer_value(value, mode)`.

4. **Output Handling**:
   - If `Some(result)`, print `{result}\n`.
   - If `None`, print `invalid\n`.
   - Exit with status 0.

5. **Helper Implementation (`fmt_pointer_value`)**:
   - **Preconditions/Validations**:
     - Check `value < -99 || value > 99`. If true, return `None`.
     - Check `mode != 0 && mode != 1`. If true, return `None`.
   - **Computation**:
     - Result is `value - 5`.
     - Return `Some(result)`.

## Rust ownership and safety decisions

**Ownership:**
- Inputs are owned by the CLI iterator or temporary strings. No long-lived references needed.
- `fmt_pointer_value` takes `i32` and `u8` by value (copy types). No borrowing complexity.

**Type Safety & Conversions:**
- **Parsing**: Use `str::parse::<i32>()` for `VALUE`. However, standard parsing allows whitespace. The C code explicitly rejects leading non-digit/non-sign chars but stops at the first invalid char via `strtol` and checks `end == text || *end != '\0'`.
    - To replicate C's strictness: Iterate bytes manually or ensure the string contains only valid digits/signs and no extra content.
    - Simpler robust Rust approach: Parse `i32::from_str_radix`, then verify that the entire input string was consumed (if using a custom parser) OR rely on the fact that CLI args are usually clean. Given the contract's emphasis on "no whitespace", use a strict parse function or check bounds on characters before parsing.
    - *Specific C behavior:* `strtol` skips leading whitespace? No, `strtol` does *not* skip leading whitespace if you want strict matching. Wait, `strtol` *does* skip leading whitespace. The C code checks `*text != '+' && ...`. If the text starts with space, it fails that check. So the first char must be sign or digit.
    - Rust Equivalent: Check `chars().next()`. Then parse remaining. Ensure no trailing chars.

**Bounds Checking:**
- The contract explicitly requires bounds checks for `-99..=99` and mode `0..1`.
- Signed arithmetic `value - 5` cannot overflow `i32` given the input constraints (`-99 - 5 = -104`, well within `i32::MIN`).

**Missing/Invalid State:**
- Represented by `None`.
- Invalid CLI args also lead to "invalid" output but via a different path (early exit in main).

## Boundary cases and verification

**Test Cases:**

1.  **Valid Mode 0**:
    - Input: `"50 0"`
    - Expected Output: `45\n`
    - Branch: `value` in bounds, `mode` is 0. Returns `Some(45)`.

2.  **Valid Mode 1 (Repaired UB)**:
    - Input: `"50 1"`
    - Expected Output: `45\n`
    - Branch: `value` in bounds, `mode` is 1. Returns `Some(45)`.
    - Invariant: Same result as mode 0 for same value.

3.  **Invalid Mode (2)**:
    - Input: `"50 2"`
    - Expected Output: `invalid\n`
    - Branch: Helper checks `mode != 1 && mode != 0`, returns `None`. Main prints invalid.

4.  **Value Out of Bounds (Low)**:
    - Input: `"-100 0"`
    - Expected Output: `invalid\n`
    - Branch: Helper check `-99..=99` fails.

5.  **Value Out of Bounds (High)**:
    - Input: `"100 0"`
    - Expected Output: `invalid\n`
    - Branch: Helper check `-99..=99` fails.

6.  **Leading Whitespace**:
    - Input: `" 50 0"`
    - Expected Output: `invalid\n`
    - Branch: `parse_arg` checks first char. Space is not `+`, `-`, or digit. Fails immediately in C. Rust implementation must also reject leading space.

7.  **Trailing Data**:
    - Input: `"50a 0"`
    - Expected Output: `invalid\n`
    - Branch: C `strtol` parses 50, stops at 'a'. `end != text` and `*end != '\0'`. Fails. Rust must ensure full string consumption.

8.  **Empty Args**:
    - Input: `"" ""`
    - Expected Output: `invalid\n`
    - Branch: Parsing fails (empty string not a valid int).

9.  **Non-Integer Args**:
    - Input: `"abc def"`
    - Expected Output: `invalid\n`

**Properties to Check:**
- Helper returns `None` for any mode not in `{0, 1}`.
- Helper returns `None` for any value outside `-99..=99`.
- Helper returns `Some(value - 5)` for valid inputs.
- CLI prints `invalid\n` (not panic) for all parsing errors.
- Exit status is always 0.
