## Rust interface

The program must expose exactly one public helper function at the crate root and a `main` function for CLI execution.

```rust
pub fn uninit_empty_loop(value: i32, mode: u8) -> Option<i32>
```

**Call Graph:**
1.  `main` parses `argv[1]` and `argv[2]`.
2.  If parsing succeeds, `main` calls `uninit_empty_loop(value, mode)`.
3.  If `uninit_empty_loop` returns `Some(val)`, `main` prints `val`.
4.  If `uninit_empty_loop` returns `None`, or if CLI arguments are invalid, `main` prints `invalid`.

## Observable behavior

**Input:**
*   Exactly two command-line arguments (`argv[1]`, `argv[2]`).
*   Arguments are base-10 integers.
*   Allowed characters: optional leading `+` or `-`, followed by digits `[0-9]`. No whitespace allowed within the number string.
*   Argument 1 (`value`) range: `-99` to `99`.
*   Argument 2 (`mode`) range: `0` to `1`. Note: The C code parses mode into an `int` with range `0,1`, but the Rust contract expects a `u8`. The prompt states "Modes greater than 1 are invalid", implying any non-zero mode (if we consider the broader C spec or verifier inputs) might be rejected, but specifically `mode == 0` is the only defined path. The C code limits parsed mode to 0 or 1. However, the Rust contract's `uninit_empty_loop` takes `u8`. We must handle `mode != 0` returning `None`.

**Output:**
*   **Success (`value` in range, `mode == 0`):** Prints the integer result followed by a newline (`\n`). Exit code `0`. Empty stderr.
*   **Failure (Invalid args or `mode != 0` or out-of-bounds arithmetic):** Prints `invalid\n`. Exit code `0`. Empty stderr.

**Specific Cases:**
*   `(-99, 0)` -> `Some(-97)` -> prints `-97`
*   `(99, 0)` -> `Some(101)` -> prints `101` (Note: C would overflow if `int` is 32-bit? No, `99+2=101` fits in standard int. The prompt says `(i32::MAX - 1, 0)` returns `None` before adding. This implies we must check for overflow *before* performing the addition, or rely on Rust's checked arithmetic which panics by default but should return `None` here based on the contract's intent to reject invalid ranges. The prompt explicitly says `(i32::MAX - 1, 0)` returns `None` *before adding*. This is a crucial constraint.)
*   `(7, 1)` -> `None` -> prints `invalid`
*   `(7, 2)` -> `None` -> prints `invalid` (Though CLI parser limits mode to 1, the helper must handle any `u8`).

**Exit Status:** Always `0`.

## Step-by-step implementation

1.  **Parse CLI Arguments in `main`:**
    *   Check `std::env::args().count() == 3`. If not, print `invalid\n` and exit 0.
    *   Extract `arg1` and `arg2`.
    *   Implement manual parsing or use `str.parse::<i64>()` with validation to match C's `parse_arg`. The C code forbids whitespace inside the number. Rust's `parse` might allow leading/trailing whitespace depending on context, but `args()` splits by whitespace. So `argv[1]` contains no internal whitespace.
    *   Validate `arg1` is within `-99..=99`.
    *   Validate `arg2` is within `0..=1`. (The C code limits to 0,1. The Rust contract says modes > 1 are invalid/None. To be safe and consistent with "harness calls helper directly", the CLI parser should probably restrict mode to 0 or 1, but the helper must handle any u8. Let's stick to the C behavior for CLI: parse mode as int 0-1. If the user passes `2`, C prints `invalid`. Rust should do the same.)

2.  **Implement `uninit_empty_loop(value: i32, mode: u8) -> Option<i32>`:**
    *   **Step 1: Guard Check.**
        *   If `mode != 0`, return `None`.
        *   This covers the "empty loop" undefined behavior path (mode 1 in C) and invalid modes.
    *   **Step 2: Value Range Check.**
        *   The prompt states: `(i32::MIN, 0)` and `(i32::MAX - 1, 0)` return `None` before adding.
        *   While the guard in Step 1 only checks mode, the prompt implies a broader check or that the "guard" in the contract description applies to value validity too? No, point 1 says "return None immediately if mode != 0 OR !(-99..=99).contains(&value)".
        *   So: If `value < -99` or `value > 99`, return `None`.
    *   **Step 3: Computation.**
        *   The C code computes `last = value + count - 1` effectively (since loop runs `count` times, last `i` is `count-1`). Here `count` is 3. So result is `value + 2`.
        *   We must compute `value + 2`.
        *   The prompt says `(i32::MAX - 1, 0)` returns `None` *before* adding. This implies we should check for overflow potential if the value were outside the small range? No, it says "The guard makes this addition safe." Wait, if `value` is `i32::MAX`, `value+2` overflows. But the guard `!(-99..=99).contains(&value)` ensures `value <= 99`.
        *   `99 + 2 = 101`, which does not overflow `i32`.
        *   Therefore, inside the valid range `-99..=99`, `value + 2` is always safe from `i32` overflow.
        *   Calculate `res = value.checked_add(2).unwrap_or_else(|_| unreachable!())` or simply `value + 2` because bounds guarantee safety. However, to strictly follow "return None ... before adding" for out-of-bounds, we have already returned None in Step 2.
        *   Wait, the prompt says: "For example... `(i32::MAX - 1, 0)` return `None` **before adding**." This confirms that if the value were not in `-99..=99`, we reject it. Since we already rejected out-of-bounds values in Step 2, we are guaranteed to be in a safe range for addition.
        *   Return `Some(value + 2)`.

3.  **Output Formatting:**
    *   Match the result of `uninit_empty_loop`:
        *   `Some(v)` -> `println!("{}", v);`
        *   `None` or parse failure -> `println!("invalid");`

4.  **Cleanup/Exit:**
    *   Return `0` from `main`.

## Rust ownership and safety decisions

*   **Pointers/Borrows:** No raw pointers are needed. The C `char *end` check for trailing null is handled by Rust's `parse` or manual string scanning ensuring the entire string is consumed.
*   **Allocation:** None required. Use `&str` from `std::env::args()`.
*   **Initialization:** `value` and `mode` in C are uninitialized until assignment. In Rust, we use typed variables (`i32`, `u8`) initialized by parsing results. The "uninitialized variable" bug in C (reading `last` when loop doesn't run) is eliminated by returning `None` for `mode != 0`.
*   **Signed Conversions:** Parsing CLI args yields `i64` or `isize` from standard methods, convert to `i32` after range checks.
*   **Overflow:** The guard `-99..=99` ensures that `value + 2` never overflows `i32`. Explicit overflow checks are not strictly necessary for correctness within the guard, but using `checked_add` makes intent clear. Given the prompt asks for "safe" Rust, relying on the pre-condition bound check is the key safety decision.
*   **Trait Imports:** `std::env`, `std::process`, `std::str::FromStr`.

## Boundary cases and verification

*   **Mode 1 (Empty Loop):** Input `(5, 1)`. C reads uninitialized memory. Rust returns `None` -> prints `invalid`.
*   **Mode > 1:** Input `(5, 2)`. C parses fails (range check in `parse_arg`). Rust CLI parser should reject or Helper rejects. Contract says Helper returns `None` for `mode != 0`. If CLI allows passing it, Helper handles it. CLI parser restricts to 0/1 to match C behavior "invalid".
*   **Value Boundary -99:** Input `(-99, 0)`. Result `-97`. Valid.
*   **Value Boundary 99:** Input `(99, 0)`. Result `101`. Valid.
*   **Value Out of Bounds (Helper):** Helper called directly with `(100, 0)`. Guard returns `None` -> `invalid`.
*   **Value Overflow Potential:** Helper called with `(i32::MAX, 0)`. Guard returns `None` -> `invalid`. This prevents the theoretical overflow.
*   **Trailing Whitespace in Arg:** C's `parse_arg` uses `strtol` and checks `*end != '\0'`. If argv has trailing space (unlikely from shell splitting), it might fail. Rust `args()` splits by whitespace, so `argv[1]` is clean token. `str.parse::<i32>()` is sufficient.
*   **Empty Input:** `argc != 3` check handles this.
