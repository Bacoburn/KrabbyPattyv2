## Rust interface

The crate must export exactly one public function:

```rust
pub fn uninit_short_circuit(value: i32, mode: u8) -> Option<i32>
```

**Callers:**
- `main` in the binary entry point (typically `src/main.rs`) calls this helper with parsed CLI arguments.
- The Kani verifier will call `uninit_short_circuit` directly from verification harnesses with arbitrary `i32` and `u8` inputs.

**Responsibilities of `uninit_short_circuit`:**
1. **Input Validation**: Immediately reject `value` outside `-99..=99` or `mode` not in `{0, 1}` by returning `None`. This check must happen *before* any computation.
2. **Computation (Mode 0)**: If valid and `mode == 0`, compute `3 * value - 1` and return `Some(result)`.
3. **Repaired Behavior (Mode 1)**: If valid but `mode == 1`, return `None` (representing the skipped initialization in C), rather than exhibiting undefined behavior.

**CLI Contract (`main`):**
- Parses two base-10 integer arguments from `argv[1]` and `argv[2]`.
- Calls `uninit_short_circuit`.
- Prints result or `"invalid"` on stdout followed by `\n`.
- Always exits with status 0. Never writes to stderr.

## Observable behavior

**Input Consumption:**
- The program reads exactly two command-line arguments: `VALUE` and `MODE`.
- **Parsing Rules**: Matches C's `parse_arg`:
    - First character must be `'+'`, `'-'`, or `['0'..'9']`.
    - Parsed as base-10 signed long.
    - No trailing characters allowed (`*end == '\0'`).
    - Range check: `VALUE` in `[-99, 99]`, `MODE` in `[0, 1]`.
- **Invalid Arguments**: If argc != 3, or parsing fails for either argument, print `"invalid\n"` to stdout and exit 0.

**Computation & Output:**
- **Success Case (`mode == 0`, valid value)**:
    - Computes `result = 3 * value - 1`.
    - Prints `<result>\n` to stdout.
    - Exit status 0.
- **Repaired Failure (`mode == 1`, valid value)**:
    - Returns `None`.
    - CLI prints `"invalid\n"` to stdout (treating the "skipped" state as invalid output for display purposes, consistent with C's undefined behavior being replaced by a specific None case in contract, but wait: The contract says "Print the returned integer... Print 'invalid' ... for ... None". Since Mode 1 returns `None`, the CLI *must* print "invalid").
    - Exit status 0.
- **Validation Failure (out of range values or modes)**:
    - Returns `None` from helper.
    - CLI prints `"invalid\n"` to stdout.
    - Exit status 0.

**Constraints:**
- No stderr output ever.
- All paths exit with status 0.
- Stdout is strictly `<integer>\n` or `invalid\n`.

## Step-by-step implementation

1. **Implement `uninit_short_circuit(value: i32, mode: u8) -> Option<i32>`**:
   - **Step 1.1: Validate `value` range**.
     - Check `value < -99 || value > 99`. If true, return `None`.
   - **Step 1.2: Validate `mode`**.
     - Check `mode != 0 && mode != 1`. If true, return `None`.
   - **Step 1.3: Handle Mode 0 (Defined Path)**.
     - Compute `result = value.wrapping_mul(3).wrapping_sub(1)`.
       - *Note*: Since `value` is in `[-99, 99]`, `3*value` is in `[-297, 297]`. Subtracting 1 results in `[-298, 296]`. This fits comfortably within `i32::MIN..=i32::MAX` (-2B to +2B). Standard arithmetic `3 * value - 1` is safe and won't overflow. Using `wrapping_mul` is defensive but standard math is sufficient here.
     - Return `Some(result)`.
   - **Step 1.4: Handle Mode 1 (Repaired Undefined Behavior Path)**.
     - Return `None`.

2. **Implement `main()` in `src/main.rs`**:
   - **Step 2.1: Parse Arguments**.
     - Check `std::env::args().len() != 3`. If false, print `"invalid\n"` and exit 0.
     - Extract `argv[1]` (string) and `argv[2]` (string).
   - **Step 2.2: Parse `VALUE`**.
     - Use a helper or manual parsing to match C's `parse_arg`:
       - Check if string is empty. If so, invalid.
       - Check first char: must be `'+'`, `'-'`, or `in '0'..'9'`. If not, invalid.
       - Parse using `i32::from_str_radix` with base 10? No, standard `parse()` handles signs. But need to match C's strictness (no trailing chars).
       - Use `text.parse::<i64>().ok().map(|v| v as i32)` and check if `v` fits in `i32`.
       - Actually, simpler: `let value: i32 = text.parse().map_err(|_| ())?;`
       - Then verify range: `-99 <= value && value <= 99`. If not, invalid.
   - **Step 2.3: Parse `MODE`**.
     - Use `text.parse::<u64>().ok().map(|v| v as u8)`? Or just `text.parse::<i32>()` then check range `[0,1]`.
     - Verify range: `mode == 0 || mode == 1`. If not, invalid.
   - **Step 2.4: Call Helper**.
     - Let `result = uninit_short_circuit(value, mode)`.
   - **Step 2.5: Output**.
     - If `result.is_some()`, print `{result.unwrap()}\n`.
     - Else, print `"invalid\n"`.
     - Exit with code 0.

**Pseudocode for Helper:**
```rust
pub fn uninit_short_circuit(value: i32, mode: u8) -> Option<i32> {
    // Contract-required validation before computation
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    match mode {
        0 => Some(3 * value - 1),
        _ => None, // Mode 1: Repaired undefined behavior path
    }
}
```

**Pseudocode for CLI Parse:**
```rust
fn parse_non_empty_int(text: &str) -> Result<i64, ()> {
    if text.is_empty() { return Err(()); }
    let first = text.as_bytes()[0];
    if !(first == b'+' || first == b'-' || (b'0' <= first && first <= b'9')) {
        return Err(());
    }
    // Use standard parse, but check full string consumed?
    // Rust's str::parse consumes the whole string if it's a valid number.
    // However, it rejects things like "1.0". C's strtol also rejects trailing non-digits if end != text.
    // We need to ensure no trailing garbage.
    let (end_pos, _) = text.char_indices().last(); // Find last char index
    // Actually, simpler: match the regex or just check if parse succeeds and length matches?
    // Better: use `scan` or manual loop.
    
    // Simplified for Rust idiomatic:
    if let Ok(val) = text.parse::<i64>() {
        // Check if there were non-digit characters that weren't part of the sign/number
        // Rust's parse is strict about format but allows whitespace? No, str::parse doesn't trim.
        // It strictly parses an integer. If the string is "123abc", it fails.
        // So str::parse is sufficient for validity if we handle the leading char check separately 
        // to match C's specific early exit on invalid first char? 
        // Actually, if first char is invalid, parse will fail anyway. 
        // But C checks explicitly: "if (*text != '+' && ...)" returns 0 immediately.
        // Rust parse does exactly this effectively.
        
        // Wait, C's parse_arg allows " +123"? No, C check: `*text != '+'` fails if it is '+'. 
        // If it is ' ', `*text < '0'` fails. So spaces are rejected at start.
        // Rust i64::from_str does not accept leading whitespace. So `text.parse()` matches C behavior perfectly.
        
        Ok(val)
    } else {
        Err(())
    }
}
```

## Rust ownership and safety decisions

- **No Heap Allocations**: The helper takes primitive types (`i32`, `u8`) and returns a primitive wrapper (`Option<i32>`). No allocations, no pointers, no borrows across the boundary.
- **Stack-based State**: C uses local variables `reading`, `value`, `mode`. In Rust, these are stack-allocated primitives. No "uninitialized memory" risk because we never return an uninitialized variable; we always return `Option` or a computed value.
- **Undefined Behavior Prevention**:
  - The C code for Mode 1 reads `reading` which was potentially unassigned if short-circuit happened. In C, this is UB.
  - In Rust, we explicitly return `None` for Mode 1. We do *not* attempt to access an uninitialized or skipped variable. This satisfies the contract's repaired behavior.
- **Bounds Checking**:
  - `value` range check `-99..=99` prevents arithmetic edge cases that might not matter for `i32` but are semantically part of the contract.
  - Arithmetic `3 * value - 1`: For `value \in [-99, 99]`, result \in [-298, 296]. This is far from `i32::MIN/MAX`. Standard `*` and `-` are safe. No `wrapping_` needed for correctness, but `checked_mul` could be used for extreme defensiveness if inputs were larger. Here it's overkill.
- **Type Imports**: `std::env`, `std::process`, `std::io::Write`.

## Boundary cases and verification

**Test Cases for Helper (`uninit_short_circuit`):**
1. `value=0, mode=0` -> `Some(-1)` (Base case)
2. `value=99, mode=0` -> `Some(296)` (Max positive input)
3. `value=-99, mode=0` -> `Some(-298)` (Min negative input)
4. `value=100, mode=0` -> `None` (Out of range value)
5. `value=-100, mode=0` -> `None` (Out of range value)
6. `value=0, mode=2` -> `None` (Invalid mode)
7. `value=0, mode=255` -> `None` (Invalid mode)
8. `value=0, mode=1` -> `None` (Repaired UB path)

**Test Cases for CLI:**
1. `"0 0"` -> stdout: `-1\n`, exit 0
2. `"99 0"` -> stdout: `296\n`, exit 0
3. `"-99 0"` -> stdout: `-298\n`, exit 0
4. `"100 0"` -> stdout: `invalid\n`, exit 0 (Rejected by CLI parser range check or helper? Contract says helper rejects, but CLI should also reject to be consistent with "invalid" output for any failure. The contract says "Print 'invalid' ... for invalid arguments OR None". Since CLI parses `-99..=99` specifically in `parse_arg`, it would reject 100 before calling helper. Result is same: `"invalid\n"`.)
5. `"0 1"` -> stdout: `invalid\n`, exit 0 (Helper returns None)
6. `"abc 0"` -> stdout: `invalid\n`, exit 0
7. `"1 2"` -> stdout: `invalid\n`, exit 0
8. `""` (argc != 3) -> stdout: `invalid\n`, exit 0

**Verification Properties:**
- The helper must *never* panic on valid inputs within its domain, nor on invalid ones (returning `None`).
- The CLI must *never* write to stderr.
- The CLI must *always* exit with code 0.
- The "Mode 1" path is the critical repair: ensure no uninitialized read occurs in the translation logic (obvious in Rust, but conceptually important).
