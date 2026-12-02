## Rust interface

The crate root must expose exactly one public function:

```rust
pub fn uninit_partial_copy(value: i32, mode: u8) -> Option<i32>
```

**Callers:**
- `main`: Parses CLI args (`VALUE MODE`) and calls `uninit_partial_copy`. Prints the result or `"invalid"`.
- Kani/Verifier: Calls `uninit_partial_copy` directly with arbitrary `i32` and `u8`. No CLI parsing involved.

**Responsibilities within `uninit_partial_copy`:**
1. **Validation:** Reject `value` outside `-99..=99` or `mode` not `0` or `1` by returning `None`.
2. **Computation:**
   - If `mode == 0`: Return `Some(value - 9)`.
   - If `mode == 1`: Return `None` (contract-defined repair for UB).
3. **State Tracking Note:** The comment "Keep track of the populated prefix" refers to the C logic where `memcpy` copies only `count` elements. In safe Rust, we do not simulate uninitialized memory. We simply implement the logical result defined by the contract: mode 0 is well-defined, mode 1 is repaired to `None`.

## Observable behavior

**Input Consumption:**
- Two command-line arguments: `argv[1]` (VALUE) and `argv[2]` (MODE).
- Parsing rules (via `parse_arg` equivalent in C):
  - Must start with `'+'`, `'-'`, or digit `'0'..='9'`.
  - Parsed as base-10 integer.
  - No trailing characters allowed (`*end == '\0'`).
  - VALUE must be in `-99..=99`.
  - MODE must be `0` or `1`.
- If `argc != 3`, or parsing fails for either arg, output is `"invalid\n"`.

**Output:**
- **Success (Mode 0):** Print the integer result of `value - 9` followed by `\n`.
- **Repaired/Invalid (Mode 1 or Parse Fail):** Print `"invalid\n"`.
- **Exit Status:** Always `0`.
- **Stderr:** Empty in all paths.

**Numeric Limits:**
- VALUE: `-99` to `99`.
- MODE: `0` to `1`.

## Step-by-step implementation

1. **Implement `uninit_partial_copy(value: i32, mode: u8) -> Option<i32>`:**
   - **Validation:**
     - If `value < -99 || value > 99`, return `None`.
     - If `mode != 0 && mode != 1`, return `None`.
   - **Logic:**
     - If `mode == 0`: Return `Some(value - 9)`.
       - *Note:* Since `value` is in `-99..=99`, `value - 9` is in `-108..=90`. This fits in `i32` without overflow. No wrapping checks needed for standard subtraction here, but ensure strict equality semantics if the verifier cares about exact bit patterns (standard Rust subtraction is fine).
     - If `mode == 1`: Return `None`.
   - **Verification:** Ensure no uninitialized memory simulation is required; the contract explicitly defines the repaired behavior as `None`.

2. **Implement CLI `main()`:**
   - Import `std::env` and `std::process`.
   - Get arguments via `env::args()`.
   - Check length: If `args.len() != 3`, print `"invalid\n"` to stdout, exit with code `0`.
   - Parse `args[1]` as a signed integer (`i32`) or string first for validation.
     - Use `str::parse::<i32>()` but validate strict bounds `-99..=99` and format (optional sign, digits only). Alternatively, replicate C's `parse_arg` logic:
       - Check first char is `'+'`, `'-'`, or digit.
       - Use `i32::from_str_radix` or `str::parse`.
       - Verify no trailing non-whitespace (though `args` usually splits by whitespace, the C code checks `*end != '\0'` on the raw string. Since `argv` strings don't have hidden NULs inside, parsing and checking range is sufficient. However, to strictly match C's "no extra chars" rule, ensure the parsed string consumes the whole argument. `str::parse::<i32>()` fails if there are trailing non-numeric chars? No, it doesn't always. It's safer to manually parse or check `s.trim().parse()` isn't enough if spaces are valid in C? The C code uses `strtol` which stops at first invalid char. The contract says "no whitespace" between value and mode? No, CLI args are separated by whitespace. The C code parses the string from argv. If argv[1] is `"123abc"`, `strtol` returns 123 and end points to 'a'. `*end != '\0'` fails. So strict parsing is required.
       - **Implementation:** Use `value_str.trim().parse::<i32>().ok()`? No, that ignores trailing garbage if `trim` handles it? Actually `str::parse` returns error on trailing chars. Wait, `str::parse::<i32>` fails if there are trailing characters? Yes, in Rust, `"12a".parse::<i32>()` is `Err`. So standard parsing is strict enough regarding trailing content *if* the input doesn't contain whitespace inside the number representation which `str::parse` might tolerate depending on implementation? No, `str::parse` requires the whole string to be consumed.
       - **Refinement:** To exactly mimic C's `strtol` behavior on the raw `argv` slice:
         1. Check first char is sign or digit.
         2. `value_str.parse::<i32>()`. If error, invalid.
         3. Check result in `-99..=99`. If out of bounds, invalid.
     - Parse `args[2]` as a byte/u8.
       - `mode_str.parse::<u8>().ok()`.
       - Check if parsed mode is `0` or `1`.
   - **Call Helper:**
     - Let `result = uninit_partial_copy(value, mode)`.
   - **Output:**
     - If `result.is_some()`, print `{}` and `\n`.
     - If `result.is_none()`, print `"invalid\n"`.
   - **Exit:**
     - Exit with code `0` (explicitly or default).

3. **Error Handling Details:**
   - Do not use `unwrap()` on CLI parsing. Use `if let Ok(val) = ...` or `match`.
   - If any step fails (arg count, parse, range check), set a boolean flag or branch to `"invalid"` output path.

## Rust ownership and safety decisions

- **No Pointers/Allocations:** The safe translation avoids raw pointers (`*mut`, `size_t`) used in C's `memcpy`. We use standard integers.
- **Uninitialized Memory:** In C, `destination[1]` is read uninitialized if `mode == 1`. In Rust, reading uninitialized memory is UB. The contract specifies a **repaired behavior** of returning `None` for this case. Therefore, we do not need to simulate the copy or read; we simply return `None` directly when `mode == 1`.
- **Bounds Checking:** Explicit checks for `-99..=99` and `0/1` are required before computation. This mirrors the C `parse_arg` constraints but is applied explicitly in Rust.
- **Types:**
  - `value`: `i32`.
  - `mode`: `u8`.
  - Return: `Option<i32>`.
- **Intentional Wrapping/Overflow:** `value - 9` with `value = -99` results in `-108`. This is within `i32` range (`-2^31..=2^31-1`). No overflow. No need for `wrapping_sub` or checked arithmetic unless specifically testing UB, but the contract defines a safe repair path (returning `None`) for the problematic mode, and standard arithmetic for the valid mode.

## Boundary cases and verification

1. **Mode 0, Valid Range:**
   - Input: `"50 0"` -> Output: `"41\n"`.
   - Branch: `mode == 0`, value in range.
2. **Mode 1 (Repaired UB):**
   - Input: `"50 1"` -> Output: `"invalid\n"`.
   - Branch: `mode == 1` -> returns `None` -> prints "invalid".
3. **Value Out of Range:**
   - Input: `"100 0"` -> Output: `"invalid\n"`.
   - Branch: `value > 99` -> returns `None`.
4. **Mode Out of Range:**
   - Input: `"50 2"` -> Output: `"invalid\n"`.
   - Branch: `mode != 1 && mode != 0` -> returns `None`.
5. **Negative Value Edge:**
   - Input: `"-99 0"` -> Output: `"-108\n"`.
   - Branch: Min value, valid mode.
6. **Missing Args:**
   - Input: `"50"` -> Output: `"invalid\n"`.
   - Branch: Arg count check fails.
7. **Garbage Input:**
   - Input: `"abc 0"` -> Output: `"invalid\n"`.
   - Branch: Parse fails.
8. **Non-integer Mode:**
   - Input: `"50 abc"` -> Output: `"invalid\n"`.
   - Branch: Parse fails.
9. **Empty String Args (if passed as `""`):**
   - Input: `"" "0"` -> Output: `"invalid\n"`.
   - Branch: First char check fails (`*text != '+' && ...`).

**Properties to Verify:**
- `uninit_partial_copy(50, 0) == Some(41)`.
- `uninit_partial_copy(50, 1) == None`.
- `uninit_partial_copy(100, 0) == None`.
- `uninit_partial_copy(-99, 1) == None`.
- CLI output matches exactly for all above.
