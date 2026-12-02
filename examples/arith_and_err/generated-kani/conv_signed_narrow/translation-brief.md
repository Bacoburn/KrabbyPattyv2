## Rust interface

The crate root must export exactly one public function:

```rust
pub fn conv_signed_narrow(value: i32, mode: u8) -> Option<i16>
```

**Call Site:** `main` (in the binary target) calls this helper. The helper is pure and stateless. It does not perform I/O or parsing; it only validates domain constraints and performs the conversion logic.

**Responsibility Split:**
*   **Parsing/Validation:** `main` must parse CLI args, validate counts (exactly 3 tokens: program name, value arg, mode arg), check syntax (`+`, `-`, digits, no trailing chars), and enforce range [-99, 99] for value and [0, 1] for mode.
*   **Computation:** The helper `conv_signed_narrow` executes the core logic.
*   **Synchronization:** None required (single-threaded, pure function).
*   **Output:** `main` prints the result based on the `Option<i16>` return value.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments: `argv[1]` and `argv[2]`.
*   **Argument Count Check:** If `argc != 3`, print `invalid\n` and exit with status 0.
*   **Syntax Validation:** Each argument is parsed as a base-10 integer.
    *   Allowed prefixes: optional `+` or `-`.
    *   Digits: `0-9`.
    *   Termination: Must be end-of-string (`\0`). No trailing whitespace or characters allowed.
    *   Invalid syntax (non-digit start, empty string, trailing chars) results in `invalid\n`.
*   **Range Validation:**
    *   Value (`argv[1]`): Must be in `[-99, 99]`. Out of range results in `invalid\n`.
    *   Mode (`argv[2]`): Must be in `[0, 1]`. Out of range results in `invalid\n`.

**Output Behavior:**
*   **Success (Valid Args):** Calls `conv_signed_narrow(value, mode)`.
    *   If result is `Some(n)`, print `<n>\n` to stdout.
    *   If result is `None`, print `invalid conversion\n` to stdout.
*   **Failure (Invalid Args):** Print `invalid\n` to stdout.
*   **Exit Status:** Always 0.
*   **Stderr:** Must remain empty.

**Specific Failure Modes for Helper (`conv_signed_narrow`):**
1.  Mode is not 0 or 1: Returns `None`.
2.  Value is outside `[-99, 99]`: Returns `None` (guard check before computation).
3.  Valid Mode/Value but conversion to i16 fails: Technically impossible given the range guard [-99, 99], but the contract specifies using `i16::try_from(reading).ok()` as the mechanism for "narrowing". Since the guard ensures fit, this will always succeed in valid paths. However, the contract mandates returning `None` if `try_from` fails (defensive coding against verifier inputs that might bypass CLI range checks but pass helper validation? No, the helper *also* validates value range).
    *   Correction: The contract says "Inside the helper, return `None` for any value outside `-99..=99`". So the helper itself enforces this. `try_from` is used *after* range check to perform the cast safely, or simply as the conversion mechanism for mode 0.

**Repaired Behavior:**
The C code performs implementation-defined narrowing. The Rust contract explicitly rejects this path by returning `None` for modes/values that would trigger undefined/implementation-defined behavior in C (specifically Mode 1 or out-of-range values). For Mode 0 and valid range, the result is well-defined.

## Step-by-step implementation

1.  **Main: Argument Count Check**
    *   Check `args.len() == 3`. If false, print `"invalid"`, return exit code 0.

2.  **Main: Parse Value Argument**
    *   Take `argv[1]` as string.
    *   Validate syntax: First char must be `+`, `-`, or digit (`0-9`). Subsequent chars must be digits. No other characters allowed.
    *   Parse to `i64` (to avoid overflow during `str::parse`). Use `s.parse::<i64>().ok()`? No, custom parsing is safer to match C's exact behavior (no overflow handling ambiguity).
    *   *Custom Parse Logic:*
        *   If string is empty, return invalid.
        *   Check prefix: if `s[0] == '+'` or `-`, slice rest. If not digit, return invalid.
        *   Iterate remaining bytes. If any non-digit, return invalid.
        *   Convert to `i64`.
    *   Validate Range: Must be in `[-99, 99]`. If out of bounds, print `"invalid"`, exit 0.
    *   Cast `i64` to `i32` for `value`.

3.  **Main: Parse Mode Argument**
    *   Take `argv[2]` as string.
    *   Validate syntax similarly (digits only, no leading +/- allowed per C `parse_arg`? Wait, C `parse_arg` allows `+` and `-` for mode too? Yes. But range is 0-1. So `+0`, `-0` (which is 0), `+1`, `-1` (which is -1? No, max is 1).
    *   Actually, C `parse_arg` uses `long value = strtol(...)`. It allows signs. Then checks `value < minimum || value > maximum`.
    *   So Mode can be parsed as `i64`. Check if result is 0 or 1.
    *   If not 0 or 1, print `"invalid"`, exit 0.
    *   Cast to `u8` for `mode`.

4.  **Helper: Validate Inputs**
    *   Inside `conv_signed_narrow(value: i32, mode: u8)`:
    *   Check `value` in `(-99..=99)`. Note: Contract says `-99..=99`. C code uses `-99 <= value <= 99`.
    *   If value out of range, return `None`.
    *   Check `mode == 0 || mode == 1`.
    *   If mode invalid, return `None`.

5.  **Helper: Compute Result**
    *   If `mode == 1`: Return `None` (per contract: "Mode 1 returns None").
    *   If `mode == 0`:
        *   Perform safe narrowing: `i16::try_from(value).ok()`.
        *   Since value is in [-99, 99], this will always return `Some(i16)`.
        *   Return the result.

6.  **Main: Output**
    *   Call `conv_signed_narrow(value, mode)`.
    *   If `Some(n)`, print `{n}\n`.
    *   If `None`, print `invalid conversion\n`.
    *   Exit with code 0.

## Rust ownership and safety decisions

*   **String Handling:** Use `&str` for CLI args. No heap allocation needed beyond standard library internals for `parse`.
*   **Integer Parsing:** Avoid `str::parse::<i32>()` directly if you want strict C parity (though C uses `strtol` which handles overflow by clamping or setting errno, usually `LONG_MIN`/`LONG_MAX`). The contract implies simple validation. Using `str::parse::<i64>()` is safe and avoids i32 overflow issues during parsing. Then clamp/check range to `i32` limits before passing to helper.
*   **Conversion Safety:** `i16::try_from(i32)` is panicking-safe (returns `None`). This replaces the C implementation-defined behavior.
*   **Bounds Checking:** Explicit range checks `(-99..=99).contains(&value)` and `(0..=1).contains(&mode)` prevent invalid states from reaching computation.
*   **Memory:** No manual memory management. All types are `Copy`.

## Boundary cases and verification

*   **Input: `conv_signed_narrow(99, 0)`**
    *   Branch: Guard passes, Mode 0.
    *   Result: `Some(99)`.
*   **Input: `conv_signed_narrow(-99, 0)`**
    *   Branch: Guard passes, Mode 0.
    *   Result: `Some(-99)`.
*   **Input: `conv_signed_narrow(100, 0)`**
    *   Branch: Value guard fails (`> 99`).
    *   Result: `None`.
*   **Input: `conv_signed_narrow(-100, 0)`**
    *   Branch: Value guard fails (`< -99`).
    *   Result: `None`.
*   **Input: `conv_signed_narrow(50, 1)`**
    *   Branch: Mode guard passes, but Mode 1 logic executes.
    *   Result: `None` (Contract mandated rejection of bug path).
*   **Input: `conv_signed_narrow(50, 2)`**
    *   Branch: Mode guard fails.
    *   Result: `None`.
*   **CLI Edge Case: `arg1 = "99"`, `arg2 = "1"`**
    *   Output: `99\n`.
*   **CLI Edge Case: `arg1 = "-99"`, `arg2 = "0"`**
    *   Output: `-99\n`.
*   **CLI Edge Case: `arg1 = "+50"`, `arg2 = "0"`**
    *   C `parse_arg` allows `+`. Rust parser must handle `+` prefix. Result: `Some(50)`.
*   **CLI Edge Case: `arg1 = "50 "`, `arg2 = "0"`**
    *   Trailing whitespace in arg1. C `strtol` stops at space, but `end` check `*end != '\0'` catches it. Rust parser must reject trailing non-digits. Output: `invalid\n`.
*   **CLI Edge Case: `arg1 = "", "0"`**
    *   Empty string. Invalid syntax. Output: `invalid\n`.
