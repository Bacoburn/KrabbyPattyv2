## Rust interface

**Public API:**
*   `pub fn ovf_composite_score(value: i32, mode: u8) -> Option<i32>`

**Call Graph:**
1.  **`main` (CLI):** Parses CLI arguments (`VALUE`, `MODE`). Validates ranges and modes. Calls `ovf_composite_score`. Handles output formatting based on the return value (`Some` vs `None`) and input validity.
2.  **`ovf_composite_score` (Helper):** The core logic. Implements the "repaired" behavior defined in the contract. It must not panic; it returns `Option<i32>` to signal validity/repair state if necessary, though the contract specifies exact return values for valid modes.

**Responsibility Breakdown:**
*   **Parsing/Validation:** `main`. Specifically validating `-99..=99` for value and `0|1` for mode.
*   **Computation:** `ovf_composite_score`. Widen types before arithmetic.
*   **Synchronization:** None (single-threaded).
*   **Output:** `main`. `stdout` with newline. Exit code 0.

## Observable behavior

**Input Consumption:**
*   Reads exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   Format: Base-10 integer, optional leading sign (`+` or `-`), no whitespace, no trailing data (except newline implicitly handled by arg splitting).
*   Delimiters/Limits:
    *   Value: Must be in `-99..=99`.
    *   Mode: Must be `0` or `1`.

**Output & Exit Status:**
*   **Success (Valid Args):** Prints the result followed by `\n`. Exit 0.
    *   If helper returns `Some(score)`: Print `score`.
    *   If helper returns `None` (contract says "overflow"): Print `overflow`.
*   **Rejection (Invalid Args):** Prints `invalid\n`. Exit 0.
*   **Stderr:** Always empty.

**Specific Cases:**
1.  **Mode 0, Valid Value:** Returns `Some(2 * value)`.
    *   Example: `ovf_composite_score(50, 0)` -> `Some(100)`. Print `100`.
    *   Example: `ovf_composite_score(-50, 0)` -> `Some(-100)`. Print `-100`.
2.  **Mode 1, Valid Value:** Returns `Some(i32::MAX - 1)`.
    *   Note: Contract defines this as the "repaired" result for the C UB path. It does **not** depend on `value`'s magnitude within range, only that mode is valid.
    *   Example: `ovf_composite_score(0, 1)` -> `Some(i32::MAX - 1)`.
    *   Example: `ovf_composite_score(99, 1)` -> `Some(i32::MAX - 1)`.
3.  **Invalid Value Range:** Prints `invalid\n`. Exit 0.
4.  **Invalid Mode:** Prints `invalid\n`. Exit 0.
5.  **Wrong Arg Count:** Prints `invalid\n`. Exit 0.
6.  **Malformed Syntax:** Prints `invalid\n`. Exit 0.

## Step-by-step implementation

1.  **Implement `ovf_composite_score`:**
    *   **Input Guard:** Check if `value` is outside `-99..=99` OR `mode` is not `0` or `1`. If so, return `None`.
        *   *Constraint:* This guard is required for the helper to prevent verifier calls from hitting UB or invalid states directly. The CLI will also validate, but the helper must be robust.
    *   **Computation Logic:**
        *   Cast `value` and `mode` to `i64` for intermediate calculation safety.
        *   Determine `base_i64`:
            *   If `mode == 0`: `base_i64 = value as i64`.
            *   If `mode == 1`: The contract dictates the result is `Some(i32::MAX - 1)`. We can short-circuit here or compute it explicitly. To adhere strictly to "Widen before computing... subtract", let's trace the intent, but the contract overrides the result for mode 1.
            *   *Contract Repair:* For Mode 1, ignore the C logic (`base = INT32_MAX / 2; scaled = base * 3; subtract base`). The contract explicitly says: "Mode 1 returns `Some(i32::MAX - 1)`". This is a defined repair for UB.
            *   Therefore:
                ```rust
                if mode == 0 {
                    let v = value as i64;
                    // Compute 2 * value using widened arithmetic to detect overflow if necessary, 
                    // though contract says return Some(2*value). 
                    // Since input is -99..=99, 2*value is in -198..=198. 
                    // No actual i32 overflow possible here.
                    let result = (v * 2) as i32; 
                    Some(result)
                } else { // mode == 1
                    Some(i32::MAX - 1)
                }
                ```
        *   *Correction on "Widen before computing... Convert final score back with try_from":*
            The contract instruction "Widen before computing... Convert... with `try_from`" likely applies to the generic algorithmic structure if it were dynamic. However, for Mode 1, the result is constant. For Mode 0, `2 * value` with `value in [-99, 99]` fits easily in `i32`.
            Let's implement Mode 0 strictly following "Widen -> Compute -> try_from" to satisfy potential verifier strictness:
            ```rust
            if mode == 0 {
                let val = value as i64;
                let scaled = val * 2_i64; // Widened computation
                match i32::try_from(scaled) {
                    Ok(s) => Some(s),
                    Err(_) => None, // Should not happen for -99..=99
                }
            } else {
                // Mode 1: Repair defined as constant
                Some(i32::MAX - 1)
            }
            ```
    *   **Return:** `Option<i32>`.

2.  **Implement `main`:**
    *   **Arg Check:** If `env::args().count() != 3`, print `"invalid\n"` and exit 0.
    *   **Parse Value:**
        *   Get `argv[1]`.
        *   Parse as `i64` first to handle potential overflow of `i32` during parse? The contract says valid input is `-99..=99`.
        *   Use a robust parsing strategy:
            ```rust
            let value_str = args.next().unwrap(); // Already checked count
            let value_res: Result<i64, _> = value_str.parse(); 
            // Note: The C code uses strtol which handles +/-. Rust parse() does too.
            // However, we must ensure no trailing chars. Rust's i64::parse is strict? 
            // "123a" fails in Rust. So standard parse() is safer/more correct than C's loose strtol if end != '\0' was required.
            // But wait, C code checks *end == '\0'. Rust `parse` implicitly requires full string consumption for numbers? 
            // Yes, `"123a".parse::<i64>()` is Err.
            ```
        *   If parse fails (format error), goto `invalid`.
        *   Check range `-99..=99`. If out, goto `invalid`.
    *   **Parse Mode:**
        *   Get `argv[2]`.
        *   Parse as `u64` or `i64`. Let's use `u32` for mode.
        *   Check range `0..=1`. If out, goto `invalid`.
        *   Convert to `u8`.
    *   **Call Helper:**
        ```rust
        let result = ovf_composite_score(value, mode);
        match result {
            Some(score) => println!("{}", score),
            None => println!("overflow"),
        }
        ```
    *   **Exit:** `process::exit(0)` (implicit in Rust if main returns normally, but explicit is fine).

3.  **Parsing Details (Input Validation):**
    *   The C code `parse_arg` checks:
        1.  First char must be `+`, `-`, or digit.
        2.  `strtol` conversion.
        3.  `end == text` (no digits) -> Fail.
        4.  `*end != '\0'` (trailing junk) -> Fail.
        5.  Range check.
    *   Rust equivalent: `s.parse::<i64>()` handles step 1-3 and 4 implicitly (fails on trailing non-digit). Then check range in step 5.

## Rust ownership and safety decisions

**Pointers/Allocations:**
*   No heap allocations required for the core logic. Use stack-local variables.
*   `String` or `&str` from CLI args can be used directly without copying if we parse directly into integers, but `args().next()` yields `String`. We should clone or borrow carefully. Since we process sequentially and exit, borrowing is fine.

**Ownership & References:**
*   `argv` strings are owned by the runtime/argument list. We borrow them as `&str`.
*   The helper takes `i32` and `u8` (Copy types), so no reference lifetime issues.

**Safe Types & Traits:**
*   Use `std::str::FromStr` for parsing.
*   Use `i32::try_from` where mandated by contract for final conversion, though in the specific valid range of Mode 0, it's redundant. It demonstrates correct widening practice.
*   Use `u8` for mode to match contract signature.

**Bounds & Conversions:**
*   Input: CLI args are strings. Parse to `i64` first to avoid immediate overflow on input (e.g., if user passes `i32::MAX + 1`, parsing as `i32` fails, but parsing as `i64` succeeds then range check fails).
*   Arithmetic: In helper, use `i64` for intermediate calculation in Mode 0 to satisfy "Widen before computing".

## Boundary cases and verification

**Representative Inputs:**

| Input (Value Mode) | Expected Output | Branch/Invariant Exercised |
| :--- | :--- | :--- |
| `50 0` | `100\n` | Mode 0, positive value. Helper returns `Some(100)`. |
| `-50 0` | `-100\n` | Mode 0, negative value. Helper returns `Some(-100)`. |
| `0 0` | `0\n` | Mode 0, zero. Helper returns `Some(0)`. |
| `99 0` | `198\n` | Mode 0, max valid value. |
| `-99 0` | `-198\n` | Mode 0, min valid value. |
| `50 1` | `2147483646\n` (`i32::MAX - 1`) | Mode 1 (Repair). Ignores value range logic, returns constant. |
| `-99 1` | `2147483646\n` | Mode 1, min valid value. Same repair constant. |
| `100 0` | `invalid\n` | Value out of bounds (`>99`). CLI validation fails. |
| `-100 0` | `invalid\n` | Value out of bounds (`<-99`). CLI validation fails. |
| `50 2` | `invalid\n` | Mode out of bounds. CLI validation fails. |
| `50 -1` | `invalid\n` | Mode negative. CLI validation fails. |
| `abc 0` | `invalid\n` | Parse error (syntax). |
| `50 abc` | `invalid\n` | Parse error (syntax). |
| `50` | `invalid\n` | Arg count mismatch (argc != 3). |
| `50 0 0` | `invalid\n` | Arg count mismatch (argc > 3? Contract says "Read exactly two arguments". Usually implies argc==3. C code checks `argc != 3`). |
| `+50 0` | `100\n` | Leading plus sign handled by parser. |

**Verification Properties:**
*   Helper must return `None` ONLY if input is invalid *per the helper's own guard*. But the contract says: "Inside the helper, return `None` for any value outside `-99..=99` or mode other than 0 or 1."
*   Wait, the CLI also validates these. If the verifier calls the helper directly with out-of-bounds values, it must get `None`. The CLI should NOT call the helper with out-of-bounds values if it wants to print "invalid".
    *   *Clarification:* The contract says: "For a valid argument pair whose helper returns `None`, print `overflow`."
    *   This implies the CLI MUST pass *valid* arguments (in range) to the helper. If the CLI detects out-of-range, it prints `invalid` and does **not** call the helper (or calls it but ignores the result? No, that would be inefficient and confusing).
    *   Therefore:
        1.  CLI checks range. If bad -> `invalid`.
        2.  If good range, call helper.
        3.  Helper should theoretically return `Some` for all valid ranges defined in contract (Mode 0 and 1 are always `Some`).
        4.  Where does `None` come from? The contract says "return `None` for any value outside...". This is a guard *inside* the helper for verifier robustness. It doesn't necessarily mean `None` happens for valid CLI inputs.
        5.  Is there any case where valid CLI input yields `None`? No, because Mode 0 and 1 are fully covered.
        6.  So "overflow" output might be unreachable in normal CLI use unless the contract implies a different overflow condition not covered by range checks? "Signed overflow. The product overflows before a subsequent subtraction..." This describes the C bug. The Rust repair avoids it.
        7.  Conclusion: In this specific translation, `None` is only returned by the helper if called with invalid inputs (which CLI prevents). The "overflow" print path exists to satisfy the contract interface for potential verifier calls or hypothetical expansions, but for standard CLI usage, it's unreachable unless the range checks are removed.
        8.  **However**, I must implement the logic exactly as specified.
            *   Helper: `if out_of_range { return None }`.
            *   CLI: `if parse_fail || out_of_range { print invalid; exit }`.
            *   CLI calls helper only if in range.
            *   Result is always `Some`.

**Note on "Overflow" Output:**
The contract states: "For a valid argument pair whose helper returns `None`, print `overflow`". Since my implementation of Mode 0/1 with guarded inputs never returns `None`, this path is dormant for valid CLI inputs. This is consistent with the "repair" removing the UB/overflow condition.
