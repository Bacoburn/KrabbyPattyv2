## Rust interface

**Public Helper:**
```rust
pub fn oob_bitset_word(value: i32, mode: u8) -> Option<i32>
```
*   **Scope**: Crate root.
*   **Callers**: `main`.
*   **Logic Distribution**:
    *   **Parsing & Validation**: Handled in `main` (CLI limits `-99..=99` for value, `0..=1` for mode). The helper must also enforce these constraints internally as a safety net for verifier calls.
    *   **Computation**: Inside `oob_bitset_word`. Logic differs by mode: Mode 0 performs bitwise lookup; Mode 1 is invalid/undefined in C, repaired to return `None`.
    *   **Synchronization**: None (single-threaded).
    *   **Output**: In `main` via `println!`.

## Observable behavior

**Input Consumption:**
*   Source: Command-line arguments (`argv[1]`, `argv[2]`).
*   Format: Two whitespace-separated base-10 integers. Optional leading `+` or `-`. No trailing whitespace allowed within the token (parsed as strings).
*   Validation Limits (CLI):
    *   `VALUE`: Integer in range `[-99, 99]`.
    *   `MODE`: Integer in range `[0, 1]`.

**Output & Exit Status:**
*   **Success/Valid Result**: Prints the computed integer followed by `\n` to `stdout`. Exit status `0`. `stderr` is empty.
*   **Invalid Input/Missing Args/Helper Returns None**: Prints `invalid\n` to `stdout`. Exit status `0`. `stderr` is empty.
*   **Mode 1 Behavior**: The C source exhibits undefined behavior (OOB access). The contract requires returning `None` from the helper, resulting in `main` printing `invalid\n`.

**Edge Cases:**
*   Non-integer input: Rejected by parsing logic.
*   Out-of-range integers: Rejected by range checks.
*   Extra arguments: `argc != 3` check rejects them.

## Step-by-step implementation

1.  **Implement `oob_bitset_word(value: i32, mode: u8) -> Option<i32>`**:
    *   **Constraint Check (Pre-computation)**:
        *   If `value < -99` or `value > 99`, return `None`.
        *   If `mode != 0` and `mode != 1`, return `None`.
    *   **Mode Branching**:
        *   **If `mode == 1`**: Return `None` (Repaired UB).
        *   **If `mode == 0`**: Compute the result:
            1.  Calculate `abs_val = value.abs()` (safe because `value` is in `-99..=99`, so `abs_val` fits in `i32`).
            2.  Calculate `bit_index = abs_val % 64`.
            3.  **Word Selection**: The C code accesses `words[bit / 32]`.
                *   If `mode == 0`, `bit_index` is `0..=63`. `bit_index / 32` is `0` or `1`. This fits within the static array `const words[] = {0x55555555, 0xaaaaaaaa}`.
                *   *Note*: The contract description mentions "Look up the word with `.get(bit / 32)`". In Mode 0, this is safe in bounds. In Mode 1 (handled above), it would be OOB. Since we return `None` for Mode 1, we only perform the lookup here.
            4.  **Bit Extraction**:
                *   Extract word: `word = if bit_index < 32 { words[0] } else { words[1] };` (using constant values directly or a static array).
                *   Shift amount: `shift = bit_index % 32`.
                *   Result bit: `(word >> shift) & 1`.
            5.  **Final Formula Verification**: The contract specifies the return as `Some(i32::from((value.abs() % 2 == 0) != (value.abs() % 64 >= 32)))`. Let's trace this to ensure it matches the bitwise op.
                *   `words[0]` is `0x55555555` (binary `0101...`). Bit at index `i` is `1` if `i` is even, `0` if `i` is odd? No.
                    *   Index 0 (LSB of word 0? C shifts right): `0x55...55 & 1` -> LSB is 1? Wait. `0x5 = 0101`. LSB is 1. `0x5 >> 1 & 1` is 0.
                    *   Let's look at `0x55555555`. In binary, it is alternating `0101...` starting from MSB? No, little-endian representation in memory vs integer value. The value `0x55555555` has bit 0 set (odd positions in 0-indexed from LSB are 1? No. Bit 0 is 1. Bit 1 is 0. Bit 2 is 1.)
                    *   Actually, `0x5 = 0101_2`. The lowest bit (bit 0) is 1. The next (bit 1) is 0. So even bits are 1, odd bits are 0?
                    *   Let's check `0xaaaaaaaa`. `A = 1010`. Bit 0 is 0, Bit 1 is 1. So even bits are 0, odd bits are 1.
                *   The C code: `words[bit / 32] >> (bit % 32) & 1`.
                    *   If `bit < 32`, we use `words[0]` (`0x55555555`). We shift right by `bit % 32`. The LSB of the shifted value corresponds to the bit at `bit % 32` in the original word.
                    *   If `bit >= 32`, we use `words[1]` (`0xaaaaaaaa`).
                *   Contract Formula: `(value.abs() % 2 == 0) != (value.abs() % 64 >= 32)`
                    *   Let `A = value.abs() % 64`.
                    *   Term 1: `A % 2 == 0` (True if A is even).
                    *   Term 2: `A >= 32` (True if bit index is in the second word).
                    *   Result is `Some(1)` if XOR is true, `Some(0)` if false.
                    *   Let's map:
                        *   Case A even, A < 32: `True != False` -> `True` (1). Word 0, even bit index -> LSB of word 0 is 1. Correct.
                        *   Case A odd, A < 32: `False != False` -> `False` (0). Word 0, odd bit index -> Bit 1 of word 0 is 0. Correct.
                        *   Case A even, A >= 32: `True != True` -> `False` (0). Word 1, even bit offset (global bit 32+). Word 1 (`0xaaaaaaaa`) has bit 0 as 0. Correct.
                        *   Case A odd, A >= 32: `False != True` -> `True` (1). Word 1, odd bit offset. Word 1 bit 1 is 1. Correct.
            6.  Return `Some(result_as_i32)`.

2.  **Implement `main()`**:
    *   Check `std::env::args().count()`. If not 3, print `invalid` and exit 0.
    *   Parse `args[1]` to `value`:
        *   Use `str.parse::<i32>()`. Handle error by printing `invalid` and exiting 0.
        *   Check range `-99..=99`. If out of bounds, print `invalid` and exit 0.
    *   Parse `args[2]` to `mode`:
        *   Use `str.parse::<u8>()` or `i32` then cast/check. Since mode is 0/1, parsing as `u8` is safe if value is small. Better: parse as `u8` or `i32`. Contract says `mode: u8`. Let's parse to `u8` via `str.parse::<u8>()`.
        *   If parse fails, print `invalid` and exit 0.
        *   Check range `0..=1`. If not 0 or 1, print `invalid` and exit 0.
    *   Call `oob_bitset_word(value, mode)`.
    *   If `None`, print `invalid\n`.
    *   If `Some(val)`, print `{val}\n`.
    *   Exit with status 0.

3.  **Cleanup**: No manual memory management required in safe Rust.

## Rust ownership and safety decisions

*   **Static Data**: The array `words` is static constant data. Use `[u32; 2]` or two const values.
*   **Integer Types**:
    *   `value`: `i32`.
    *   `mode`: `u8`.
    *   Intermediate bit calculations: Use `u32` or `usize` for bit shifts to avoid undefined behavior warnings in Rust regarding negative shifts (though `abs()` ensures non-negative). The C code casts to `unsigned`. In Rust, shifting by `bit % 32` where `bit` is derived from `abs() % 64` results in a shift amount `< 32`.
*   **Abs Overflow**: `value.abs()` for `i32::MIN` overflows. However, the contract restricts input to `-99..=99`, so `i32::abs()` is safe. If the verifier calls with `i32::MIN`, `abs()` panics in debug/release unless handled.
    *   *Correction*: The contract says "Kani calls the helper directly across the full `i32` and `u8` domains." And "Inside the helper, reject values outside `-99..=99`... before computing".
    *   Therefore, we must check bounds **before** calling `.abs()`. If `value == i32::MIN`, it is outside `-99..=99`, so it returns `None` immediately. No overflow panic occurs.
*   **Bounds Checking**:
    *   Mode 0: `bit / 32` is either 0 or 1. Array access is safe.
    *   Mode 1: We return `None` early, preventing OOB access logic.

## Boundary cases and verification

*   **Input: `-99 0`**:
    *   `abs(-99) = 99`. `99 % 64 = 35`.
    *   Word index: `35 / 32 = 1` (Second word `0xaaaaaaaa`).
    *   Bit index: `35 % 32 = 3`.
    *   `0xaaaaaaaa >> 3 & 1`. `A=1010`, bit 3 is 1? `...1010`. Bits: 0(0), 1(1), 2(0), 3(1). Yes. Result `Some(1)`.
*   **Input: `99 0`**: Same as above (abs value same).
*   **Input: `-99 1`**:
    *   Returns `None` -> `invalid`.
*   **Input: `0 0`**:
    *   `abs(0) = 0`. Bit 0. Word 0 (`0x55555555`). Bit 0 is 1. Result `Some(1)`.
*   **Input: `64 0`**:
    *   `abs(64) = 64`. `64 % 64 = 0`. Bit 0. Word 0. Result `Some(1)`. (Cycles back).
*   **Input: `32 0`**:
    *   `abs(32) = 32`. `32 % 64 = 32`. Word index `1`. Bit index `0`. Word 1 (`0xaaaaaaaa`) bit 0 is 0. Result `Some(0)`.
*   **Input: `100 0`**:
    *   Rejected by range check -> `invalid`.
*   **Input: `-100 0`**:
    *   Rejected by range check -> `invalid`.
*   **Input: `50 2`**:
    *   Mode 2 rejected -> `invalid`.
*   **Input: `abc def`**:
    *   Parse error -> `invalid`.
*   **Input: (no args)**:
    *   argc check -> `invalid`.
