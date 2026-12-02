## Rust interface

The crate root must expose exactly one public function:

```rust
pub fn ovf_running_total(value: i32, mode: u8) -> Option<i32>
```

**Callers:**
- `main` (or the CLI entry point) parses command-line arguments and calls `ovf_running_total`.
- The verifier (Kani/model checker) may call `ovf_running_total` directly with any `i32`/`u8 inputs.

**Responsibilities within `ovf_running_total`:**
1. **Validation**: Reject `value` outside `-99..=99` and `mode` not in `{0, 1}` by returning `None`.
2. **Computation**: Apply two fixed adjustments (`+2`, then `+3`) using checked arithmetic. Propagate `None` on overflow.
3. **Mode Logic**: For `mode == 1`, the C code has undefined behavior (starts at `INT32_MAX - 2`). The Rust contract defines the repair: return `None` immediately for any `mode != 0`.

**Responsibilities within `main`:**
1. Parse exactly two arguments from `argv[1]` and `argv[2]`.
2. Validate syntax, range (`-99..=99`), and mode (`0` or `1`).
3. Call `ovf_running_total`.
4. Output:
   - `"invalid\n"` if parsing fails or validation fails inside the helper (though the contract says the helper returns `None` for bad values, the CLI must distinguish between "parsing/validation failure" and "computational overflow").
   - `"overflow\n"` if the helper returns `None` due to the mode-1 repair or actual arithmetic overflow.
   - `"{result}\n"` if the helper returns `Some(result)`.
5. Exit with status 0. All output to stdout; stderr remains empty.

## Observable behavior

**Input:**
- Command-line arguments: `VALUE MODE` (two strings).
- `VALUE`: Base-10 integer, optional leading `+` or `-`, no whitespace. Range: `-99..=99`.
- `MODE`: Base-10 integer (`0` or `1`). No leading zeros allowed for non-zero? The C code uses `strtol` which handles standard parsing. `parse_arg` checks `end == text` and `*end != '\0'`.

**Validation & Errors:**
- **Missing/wrong arg count**: `< 3` or `> 3` argc → print `"invalid\n"`, exit 0.
- **Parse failure**: Invalid characters, trailing garbage, out of `long` range → print `"invalid\n"`, exit 0.
- **Range failure**: `value < -99` or `value > 99` → print `"invalid\n"`, exit 0.
- **Mode failure**: `mode != 0` and `mode != 1` (i.e., `2..=u8::MAX`) → print `"invalid\n"`, exit 0.

**Computation Results:**
- **Valid input, Mode 0**: Returns `Some(value + 5)`. Output: `"{value + 5}\n"`.
- **Valid input, Mode 1**: Contract defines repair as `None`. Output: `"overflow\n"`.
- **Valid input, Arithmetic Overflow**: If `value + 2` or `(value + 2) + 3` overflows `i32`, return `None`. Output: `"overflow\n"`. Note: Since `value \in [-99, 99]`, `value + 5 \in [-94, 104]`, which fits in `i32`. Thus, arithmetic overflow is impossible for valid inputs. The only way to get `None` from the helper is Mode 1 or invalid input (but invalid input is caught before helper call).

**Output Specification:**
- All output via `println!` or equivalent to stdout.
- Exit status: always `0`.
- Stderr: empty.

## Step-by-step implementation

1. **Parse CLI Arguments**:
   - Check `argc == 3`. If not, print `"invalid"` and exit 0.
   - Parse `argv[1]` as `i32`:
     - Check for valid format (optional sign, digits only, no trailing chars).
     - Check range `-99..=99`.
     - If invalid, print `"invalid"` and exit 0.
   - Parse `argv[2]` as `u8` (or `i32` then cast/check):
     - Check for valid format.
     - Check range `0..=1`.
     - If invalid, print `"invalid"` and exit 0.

2. **Call Helper**:
   - Invoke `ovf_running_total(value, mode)`.

3. **Handle Result**:
   - If `Some(result)`, print `"{result}"` followed by newline.
   - If `None`, print `"overflow"` followed by newline.
   - Exit 0.

4. **Helper Implementation (`ovf_running_total`)**:
   - **Guard Check**:
     - If `value < -99 || value > 99`, return `None`.
     - If `mode != 0 && mode != 1`, return `None`.
   - **Mode 1 Repair**:
     - If `mode == 1`, return `None` immediately (repaired UB).
   - **Computation**:
     - Let `total = checked_add(value, 2)`.
     - If `total.is_none()`, return `None`.
     - Let `result = checked_add(total.unwrap(), 3)`.
     - If `result.is_none()`, return `None`.
     - Return `Some(result.unwrap())`.

**Pseudocode for Helper:**
```rust
pub fn ovf_running_total(value: i32, mode: u8) -> Option<i32> {
    if !(-99..=99).contains(&value) || (mode != 0 && mode != 1) {
        return None;
    }
    if mode == 1 {
        return None;
    }
    
    let total = value.checked_add(2)?;
    let result = total.checked_add(3)?;
    
    Some(result)
}
```

## Rust ownership and safety decisions

- **Types**: Use `i32` for values to match C `int32_t`. Use `u8` for mode to match contract signature.
- **Parsing**: Use `str::parse::<i32>()` or manual validation. The C code uses `strtol` and checks bounds manually. In Rust, we can use `parse` and then range checks. However, `str::parse` might panic on overflow if not handled? No, it returns `Result`. But we need to check for *trailing* characters (no whitespace allowed). So manual parsing or regex is safer than just `parse()`.
  - Manual check: Ensure string starts with `[+-]?[0-9]+` and has no trailing chars. Or use a crate like `nom`, but standard lib only is required.
  - Simpler approach: Check length, check first char for sign, iterate remaining chars ensuring they are digits. Then parse the substring. Then check range.
- **Bounds Checks**: The contract requires guarding `value` in `[-99, 99]`. This must be done *before* arithmetic to ensure safety logic holds, though `checked_add` handles overflow. The guard is also a validity check.
- **Signed Conversion**: `mode` is `u8`. Comparison `mode != 0 && mode != 1` is safe.
- **No Heap Allocations**: Avoid dynamic allocations for performance/simplicity. Use stack types.

## Boundary cases and verification

**Representative Inputs:**
1. `50 0`: `value=50`, `mode=0`. Valid. Output: `"55"`. Exercises normal path.
2. `-99 0`: `value=-99`, `mode=0`. Valid. Output: `"-94"`. Exercises lower bound.
3. `99 0`: `value=99`, `mode=0`. Valid. Output: `"104"`. Exercises upper bound.
4. `50 1`: `value=50`, `mode=1`. Valid input, repaired UB. Output: `"overflow"`.
5. `100 0`: `value=100`. Out of range. Output: `"invalid"`.
6. `-100 0`: `value=-100`. Out of range. Output: `"invalid"`.
7. `50 2`: `mode=2`. Invalid mode. Output: `"invalid"`.
8. `abc 0`: Parse failure. Output: `"invalid"`.
9. `50 0x`: Parse failure (trailing hex). Output: `"invalid"`.
10. ` 50 0`: Leading whitespace in VALUE? C code checks first char is `[+-0-9]`. Space fails. Output: `"invalid"`.
11. `+50 0`: Positive sign allowed. Output: `"55"`.
12. `-50 0`: Negative sign allowed. Output: `"-45"`.

**Verification Properties:**
- For any `value \in [-99, 99]` and `mode=0`, `ovf_running_total` returns `Some(value + 5)`.
- For any `value` and `mode=1`, `ovf_running_total` returns `None`.
- For any invalid `value` or `mode`, `ovf_running_total` returns `None`.
- The CLI maps helper `None` (except internal validation errors which are pre-filtered) to `"overflow"`.
- No panic paths in valid execution.
