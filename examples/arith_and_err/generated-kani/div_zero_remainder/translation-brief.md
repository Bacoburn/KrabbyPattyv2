## Rust interface

The crate root must expose:

```rust
pub fn div_zero_remainder(value: i32, mode: u8) -> Option<i32>
```

**Call Sites:**
*   `main` (or equivalent CLI entry point) parses `argv` and calls `div_zero_remainder`.
*   The verifier/Kani harness may call `div_zero_remainder` directly with arbitrary `i32` and `u8` values.

**Responsibility Split:**
1.  **Parsing/Validation**: `main` handles `argc`, argument syntax, range checks (-99..=99 for value, 0..=1 for mode).
2.  **Computation/Guard**: `div_zero_remainder` implements the business logic:
    *   Guard: Returns `None` if `value` is outside `-99..=99` OR `mode` is not 0 or 1.
    *   Logic: If guard passes, computes result based on mode.
3.  **Output/CLI**: `main` handles printing results (`invalid`, number, or `division error`) and exit status 0.

## Observable behavior

**Input:**
*   Exactly two command-line arguments (strings).
*   Arg 1: Base-10 integer string, optional leading sign (`+`/`-`), digits only. Range `-99` to `99`.
*   Arg 2: Base-10 integer string, optional leading sign, digits only. Range `0` to `1`.
*   No whitespace between tokens or around them within the argument strings (handled by `strtol`/parsing logic).

**Output:**
*   **Success/Valid Input**: Prints the result integer followed by `\n` to stdout.
    *   Mode 0: `Some(result)` printed as string.
    *   Mode 1: Handled in next section.
*   **Helper Returns None (Mode 1)**: Prints `division error\n` to stdout.
*   **Invalid Input** (wrong arg count, bad syntax, out of range): Prints `invalid\n` to stdout.

**Exit Status:**
*   Always `0`.
*   `stderr` must be empty.

**Edge Cases & Defaults:**
*   Empty args: Treated as invalid syntax.
*   Trailing data in args: `strtol`/parser must ensure full consumption (no trailing chars).
*   Mode 1 C UB repair: In Rust, Mode 1 explicitly returns `None`, mapped to "division error".

## Step-by-step implementation

### 1. Helper Function: `div_zero_remainder`

1.  **Guard Check**:
    *   Check `value`. If `value < -99 || value > 99`, return `None`.
    *   Check `mode`. If `mode != 0 && mode != 1`, return `None`.
2.  **Mode Logic**:
    *   If `mode == 0`:
        *   Compute `abs_val = value.wrapping_abs()`. (Note: `-99` fits in i32, no overflow risk for abs).
        *   Use `checked_rem`: `abs_val.checked_rem(7)`.
        *   Since `abs_val` is non-negative and 7 is positive, this should succeed. Return `Some(result)`.
    *   If `mode == 1`:
        *   Return `None`.
3.  **Order**: Guard checks MUST precede computation to prevent Kani from exploring invalid states that don't map to defined behavior in the contract context (though here the guard just filters, it's a requirement).

### 2. CLI Parsing in `main`

1.  **Arg Count**: Check `env::args().count() == 3`. If not, print `invalid\n` and exit 0.
2.  **Parse Value**:
    *   Take `argv[1]`.
    *   Validate syntax: Must match regex `/^[-+]?[0-9]+$/` or use robust manual parsing.
    *   Parse i32 manually to ensure range `-99..=99`.
        *   Check for optional prefix (`+`/`-`).
        *   Parse digits into `i64` first to prevent overflow during parsing, then check range and cast to `i32`.
    *   If syntax invalid or out of range, print `invalid\n` and exit 0.
3.  **Parse Mode**:
    *   Take `argv[2]`.
    *   Validate syntax similarly.
    *   Parse i32 (or u8) to check range `0..=1`.
    *   If syntax invalid or out of range, print `invalid\n` and exit 0.
4.  **Compute & Print**:
    *   Call `div_zero_remainder(value, mode as u8)`.
    *   Match on result:
        *   `Some(n)` -> Print `format!("{}", n)\n`.
        *   `None` -> Print `division error\n`.

### 3. Helper Function Implementation Details (Rust Counterparts to C)

*   **C `abs()`**: Use `i32::abs()`. Note: In C, `abs(INT_MIN)` is UB. In Rust, `i32::abs()` is defined for `-99`, so it's safe.
*   **C `%` operator**: Rust `%` works similarly for positive operands. However, contract mandates `checked_rem`. Use `val.checked_rem(7)`.
*   **Parsing**: Do not use `str::parse::<i32>()` directly if you need to strictly enforce no trailing chars and specific range checks easily without panicking on parse error in a way that hides "invalid" vs "overflow". Manual parsing is safer for strict CLI contracts.

**Pseudocode for Parser:**

```rust
fn parse_int(s: &str, min: i32, max: i32) -> Option<i32> {
    if s.is_empty() { return None; }
    
    let mut chars = s.chars();
    let sign = match chars.next() {
        Some('+') => 1,
        Some('-') => -1,
        c if (c >= '0' && c <= '9') => 1,
        _ => return None, // Invalid start char
    };
    
    // If it was a sign, next char must be digit
    if sign != 1 || chars.clone().next().is_none() { 
       // Re-check logic: if first was '-', we need at least one more digit.
       // Actually, simple regex `/^[-+]?[0-9]+$/` is easier to verify correctness.
    }
    
    // More robust approach:
    if !s.matches(char::is_ascii_digit).count() == s.len().saturating_sub(1) && 
       (s.starts_with('+') || s.starts_with('-') || s.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)) {
           // This logic is messy. Use a simple state machine or regex if allowed, 
           // but since "standard library only" and no external crates:
    }

    // Simplified robust parse:
    let bytes = s.as_bytes();
    if bytes.is_empty() { return None; }
    
    let mut i = 0;
    let mut sign = 1;
    
    if bytes[i] == b'-' {
        sign = -1;
        i += 1;
    } else if bytes[i] == b'+' {
        i += 1;
    }
    
    if i >= bytes.len() { return None; } // Only sign provided
    
    let mut res: i64 = 0;
    while i < bytes.len() {
        let digit = bytes[i].wrapping_sub(b'0');
        if digit > 9 { return None; } // Not a digit
        res = res * 10 + digit as i64;
        
        // Check overflow before it happens in i32 context, but we use i64 accumulator
        if res > (max.abs().max(min.abs()) as i64) * 10 + 9 { 
             // Rough overflow check for i64 is fine, cast later to i32
        }
        i += 1;
    }
    
    let val = (res * sign) as i32;
    
    if val < min || val > max { return None; }
    
    Some(val)
}
```

## Rust ownership and safety decisions

*   **Input Strings**: Borrowed `&str` from `&[String]` or `&OsStr`. No heap allocation for parsing integers. Use `as_bytes()` to avoid UTF-8 overhead/complexity for ASCII digits.
*   **Integer Types**: Use `i32` for values and modes. Use `i64` temporarily during manual parsing accumulation to prevent overflow errors before range checks.
*   **Bounds Checks**: Explicit `if val < min || val > max` is required because the contract specifies strict ranges (-99..=99, 0..=1).
*   **Abs Overflow**: The value `-2147483648` causes overflow in `abs()`. However, the guard limits input to `-99..=99`, so `value.abs()` is always safe. No `wrapping_abs` or `checked_abs` strictly needed for correctness within guard, but `abs()` is fine.
*   **Remainder**: `checked_rem(7)` will never panic in Rust (unlike `/`) and returns `Option`. Since divisor is non-zero literal 7, it's safe if the input to remainder (`value.abs()`) is valid i32. The result of `abs()` is always positive, so standard `%` semantics hold.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0**:
    *   Input: `14 0` -> `abs(14)%7 = 0` -> Output: `0\n`
    *   Input: `-15 0` -> `abs(-15)%7 = 1` -> Output: `1\n`
    *   Input: `99 0` -> `abs(99)%7 = 1` -> Output: `1\n`
    *   Input: `-99 0` -> `abs(-99)%7 = 2` -> Output: `2\n` (Exercises negative abs and max bound)

2.  **Valid Mode 1**:
    *   Input: `50 1` -> Helper returns `None` -> Output: `division error\n`
    *   Input: `-99 1` -> Helper returns `None` -> Output: `division error\n` (Exercises min bound with invalid mode)

3.  **Invalid Modes**:
    *   Input: `50 2` -> Guard fails (`mode != 0 && mode != 1`) -> Returns `None`? 
        *   *Wait*: Contract says "Return None for any value outside... OR mode other than 0 or 1".
        *   Then it says: "For a valid argument pair whose helper returns None, print division error".
        *   Does invalid mode constitute a "valid argument pair"? No. The CLI parser should catch `mode` out of 0..=1.
        *   So, if CLI passes `mode=2`, it prints `invalid\n`. It never calls the helper.
    *   Input: `50 -1` -> CLI parser rejects -> `invalid\n`.

4.  **Invalid Values**:
    *   Input: `100 0` -> CLI parser rejects (>99) -> `invalid\n`.
    *   Input: `-100 0` -> CLI parser rejects (<-99) -> `invalid\n`.
    *   Input: `abc 0` -> CLI parser rejects (syntax) -> `invalid\n`.

5.  **Edge Parsing**:
    *   Input: `+50 0` -> Valid (+ allowed) -> `1\n`.
    *   Input: `-0 0` -> Value 0 -> `0\n`.
    *   Input: ` 50 0` (leading space in arg) -> CLI parser rejects if strict, or `strtol` might handle it? Contract says "no whitespace". The C code uses `strtol` which skips leading whitespace. **CRITICAL**: The Rust contract says "each is a base-10 integer... with no whitespace". We must enforce NO whitespace inside the argument string itself. If the input is `" 50"`, it should be `invalid`. Manual parsing ensures this (first char check).

6.  **Kani/Verifier Direct Calls**:
    *   Call `div_zero_remainder(100, 0)` -> Returns `None` (Guard fails).
    *   Call `div_zero_remainder(50, 2)` -> Returns `None` (Guard fails).
    *   Call `div_zero_remainder(0, 0)` -> Returns `Some(0)`.

**Properties to Verify:**
*   Helper returns `None` exactly when guard conditions fail.
*   CLI prints `invalid\n` for any input caught by parser ranges/syntax.
*   CLI prints `division error\n` only when parser succeeds but mode is 1.
*   Exit code is always 0.
