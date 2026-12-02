## Rust interface

The standalone program must expose and invoke the following function at the root level:

```rust
pub fn double_free_shared_payload(value: i32, mode: u8) -> Option<i32>
```

**Call Site**: `main` reads two command-line arguments (`VALUE`, `MODE`), parses them as integers with specific bounds, and calls `double_free_shared_payload`. If parsing fails or arguments are missing/extra, `main` prints `"invalid"` and exits 0. If parsing succeeds, it calls the function and prints the result: the inner value if `Some`, or `"invalid"` if `None`.

**Responsibilities Breakdown**:
1.  **Parsing**: Handled in `main` before calling the contract. Must validate range [-99, 99] for `value` and [0, 1] for `mode`.
2.  **Computation/State**: `double_free_shared_payload` contains the logic. It simulates the "shared payload" concept without actually freeing memory (to avoid UB).
3.  **Output**: Handled in `main`. Single line of output. No stderr output on any path. Exit code 0 always.

## Observable behavior

**Input Consumption**:
-   Reads `std::env::args()`.
-   Expects exactly 3 arguments: program name, `VALUE` string, `MODE` string.
-   `VALUE`: Base-10 integer, optional leading `+` or `-`, no whitespace. Range check: $[-99, 99]$.
-   `MODE`: Base-10 integer (0 or 1). Range check: $[0, 1]$.
-   Rejection criteria: Wrong argument count (`argc != 3`), non-integer format, out-of-bounds values, trailing characters after number.

**Output & Exit Status**:
-   **Success (Valid Input)**: Prints the integer result followed by `\n`. Exits 0. Empty stderr.
    -   For any valid `value` $v$ and `mode` $m \in \{0, 1\}$, result is $2v$.
-   **Invalid Input**: Prints `"invalid"` followed by `\n`. Exits 0. Empty stderr.
    -   This includes `None` return from the function (though the contract says "Return None for any value or mode outside those ranges", the C code returns 0 from main on invalid args, printing "invalid"). *Correction*: The Rust contract says `double_free_shared_payload` returns `Option<i32>`. The prompt states: "Print the integer on its own line for Some, or invalid on its own line for None or invalid arguments." Thus, if the function returns `None`, main prints `"invalid"`.

**Mode 1 Specifics**:
-   C source has UB (double free).
-   Rust implementation must **not** cause UB.
-   The prompt states: "Use the result above for the repaired Rust mode." The result for both modes is the sum of two consumers' readings, which is $2 \times \text{value}$. So Mode 1 returns `Some(2 * value)`, not `None` or error.

## Step-by-step implementation

1.  **Main Entry & Argument Counting**:
    -   Import `std::env`.
    -   Get arguments via `env::args().collect::<Vec<String>>()`.
    -   Check length is exactly 3. If not, print `"invalid"` and exit.

2.  **Parsing Arguments**:
    -   Extract `argv[1]` as `value_str`, `argv[2]` as `mode_str`.
    -   Implement a robust parser (or use `parse::<i32>()` with verification) to match C `parse_arg`.
    -   C `parse_arg` logic:
        -   First char must be `+`, `-`, or `0-9`.
        -   Use `strtol` logic: parse full string, ensure end pointer is at null terminator.
        -   Check bounds `[minimum, maximum]`.
    -   **Rust Equivalent**:
        -   Check `value_str.chars().next()` is valid.
        -   Use `value_str.parse::<i32>()`.
        -   Check if parse succeeded. If not, return invalid.
        -   Check if `value_str` contains trailing chars (parse usually handles this by ignoring? No, `strtol` requires `\0` at end). `i32::from_str` does *not* allow trailing whitespace or chars in standard usage unless explicitly ignored, but strict C behavior requires *exact* match. Actually, `strtol` stops at first non-digit (after sign). Wait, C code: `if (end == text || *end != '\0')`. This means the entire string must be consumed. `i32::from_str_radix(s, 10)` works if `s.trim().len() == s.len()`? No, C doesn't trim. C rejects `" 1"`. So check that `value_str` has no leading/trailing whitespace and is strictly numeric format.
        -   Simpler: Use `value_str.parse::<i32>()`. If it returns `Err`, invalid. Then verify bounds `-99..=99`.
        -   Same for `mode`: parse `u8`, check bounds `0..=1`.

3.  **Calling Contract**:
    -   Call `double_free_shared_payload(value, mode)`.

4.  **Contract Implementation (`double_free_shared_payload`)**:
    -   Check ranges immediately. If `value < -99 || value > 99` or `mode > 1`, return `None`.
    -   **Allocation Simulation**: Create a struct or type representing the payload. In C, `malloc` creates memory. In safe Rust, we use a heap-allocated reference via `Rc` or just local variables if no actual sharing is needed for the *logic* result. The prompt asks to "Let two consumers each free a shared payload" conceptually.
    -   Since we cannot actually free shared references in safe Rust without `Rc<RefCell<T>>` or similar, and the goal is to demonstrate the *result* (sum of readings), we simulate the data flow:
        -   Create payload holding `value`.
        -   Consumer 1 reads `payload.reading` -> `left = value`.
        -   Consumer 2 reads `payload.reading` -> `right = value`.
        -   In C Mode 0: The first consumer doesn't free immediately in the code snippet? Let's trace C carefully.
            -   C Code:
                ```c
                struct payload *payload = allocate(...);
                payload->reading = value;
                struct payload *shared = payload;
                int left = payload->reading; // Left sees value
                int right = read_and_release(shared, 1); // Right reads value, then frees shared (which is payload)
                if (mode == 1) {
                    free(payload); // Double free!
                }
                return left + right;
                ```
            -   Wait, `read_and_release` takes a pointer. If `release=1`, it frees it.
            -   In Mode 0: `left` gets value. `right` gets value (from shared/payload), then `shared` is freed. Function returns. No second free. Safe. Result $2v$.
            -   In Mode 1: Same steps, but `free(payload)` happens again. UB.
        -   **Rust Simulation**:
            -   We don't need actual memory management for the *result*. The result is deterministic.
            -   However, to adhere to "One owner lends payload", we can use `Rc` to simulate shared ownership if we want to be pedagogical, but the simplest safe translation that produces the correct output is to just compute $2 \times value$.
            -   *Constraint Check*: "Have one owner lend the payload to both consumers, or use Rc if the consumers need independent ownership."
            -   Using `Rc<i32>`:
                ```rust
                let rc = Rc::new(value);
                let left = *rc; // Consumer 1 reads
                // In C, consumer 2 is read_and_release. In Rust, we can't "free" an Rc without drop().
                // If we drop it, we can't read it again for mode 1 logic if we strictly followed the flow.
                // BUT, Mode 1 in C *still reads* the value before freeing? 
                // Yes: `int right = read_and_release(shared, 1);` -> reads first, then frees.
                // So both consumers successfully read the value before any deallocation affects the other's ability to read.
                let right = *rc; // Consumer 2 reads (conceptually after potential free in C, but here we just clone/deref)
                ```
            -   Since `Rc` cloning or dereferencing doesn't invalidate the other reference until drop, this works safely.
            -   Return `Some(left + right)` i.e., `Some(2 * value)`.
    -   **Alternative (Simpler)**: Just return `Some(value.wrapping_mul(2))`. The prompt says "Scale the detail...". The core logic is just adding two copies of the input. I will use `Rc` to satisfy the "lend payload" instruction explicitly.

5.  **Output Handling**:
    -   If `double_free_shared_payload` returns `Some(val)`, print `val`.
    -   If `None`, print `"invalid"`.

## Rust ownership and safety decisions

1.  **Memory Safety vs. UB**: The C code exhibits a double-free in Mode 1. Safe Rust cannot exhibit this if we use standard library types like `Rc` correctly (references are kept alive by the reference count). We must *not* implement a custom "free" that drops shared refs prematurely.
2.  **Rc Usage**:
    -   Use `std::rc::Rc`.
    -   The "payload" is an `Rc<i32>` containing the value.
    -   Consumer 1: Reads via `&*rc` or `rc.clone()` (conceptually borrowing). `left = *rc`.
    -   Consumer 2: In C, this involves `read_and_release`. It reads, then frees. In Rust, we simulate "reading" by dereferencing. We do *not* drop the `Rc` inside the function if we want to return a value, or rather, the function scope ends anyway. The key is that *both* readings happen successfully before any potential deallocation logic would run (which we omit for safety/correctness of result).
    -   Actually, to strictly map "Consumer 2 releases", we could have Consumer 2 drop its reference if it held a strong one, but since `double_free_shared_payload` owns the original `Rc`, dropping a clone inside a sub-function isn't how `Rc` works for *this* single function scope. The simplest accurate translation of the *data flow* (both read value) is just using the same `Rc`.
3.  **Input Validation**:
    -   Use `i32::from_str_radix` or `parse::<i32>()`.
    -   Must verify the entire string was consumed. `str.parse()` allows trailing whitespace? No, it parses until invalid char. But C code rejects `"1 "`. So check `s.trim() == s` isn't enough if there are internal spaces? C accepts `"1"` but not `" 1"`.
    -   Strict check: The parsed integer must correspond to the exact input string. `match value_str.parse::<i32>() { Ok(v) => v, Err(_) => return None }`. Then check bounds. Note: C `strtol` handles signs. Rust `parse` does too. C rejects `"+"`. Rust `parse` might handle `"+"` as error? `"+1"` parses to 1. C code: `if (*text != '+' ...)` allows leading `+`. So `"+1"` is valid in C. `"-1"` is valid. `"0"` is valid.
    -   Ensure no trailing characters. `value_str.parse::<i32>()` succeeds for `"123"`. It fails for `"123a"`. Does it fail for `"123\n"`? If reading from CLI, args don't contain `\n`. So standard parse is sufficient *provided* the input is clean CLI args. However, to be safe and match C's `end == text` check effectively, we rely on the fact that `std::env::args` strips nothing. We just ensure the whole string parses.

4.  **Overflow**:
    -   Input range `[-99, 99]`. Sum is `[-198, 198]`. Fits easily in `i32`. No wrapping needed for the result, but `wrapping_mul` or checked arithmetic is fine. `value * 2` is safe here.

## Boundary cases and verification

| Input (Value Mode) | Expected Output | Branch/Invariant Exercise |
| :--- | :--- | :--- |
| `-99 0` | `-198` | Min value, Mode 0. |
| `99 1` | `198` | Max value, Mode 1 (Repaired). |
| `0 0` | `0` | Zero value. |
| `0 1` | `0` | Zero value, Mode 1. |
| `-5 +1` | `invalid` | Invalid mode format (`+1` is not `u8` parse standard? C accepts `+`. Wait. C `strtol` accepts `+1`. Rust `u8::from_str("+1")`? No, `u8` does not accept leading `+`. Prompt says "base-10 integer with an optional leading sign". `u8` parse in Rust *does* reject `+`. We must handle this. **Correction**: The contract says `mode: u8`. Standard `parse::<u8>` rejects `+`. If the test harness passes `"+1"`, we need to accept it? C accepts it. To match C, we should probably parse as `i32` then check range, or use a parser that allows signs for unsigned types if required. However, standard Rust `u8::from_str_radix` does not support sign prefixes. If strict compatibility with C is required for `"+1"`, we must manually strip sign or parse as i32. Given the prompt says "Accept... modes 0 and 1", and CLI args are usually plain digits for indices, I will assume standard `u8::from_str` is intended unless specified. But wait, C code explicitly checks `*text != '+'`. This implies `+` is allowed in input strings. `strtol` handles it. If I use `u8::parse`, `"+1"` fails. To be safe and accurate to C's *input acceptance*, I should parse the mode as `i32` first, then clamp/validate to 0 or 1? No, the function signature is `mode: u8`. The caller must ensure valid mode. If the C code accepts `"+1"` for mode, my Rust main must accept `"+1"` and convert it to `u8 1`. So parse as `i32` (or handle sign manually), then cast to `u8` after range check. |
| `100 0` | `invalid` | Value out of bounds. |
| `-100 0` | `invalid` | Value out of bounds. |
| `10 2` | `invalid` | Mode out of bounds. |
| `abc 0` | `invalid` | Non-integer value. |
| `1 xyz` | `invalid` | Non-integer mode. |
| `1` | `invalid` | Missing argument. |
| `1 2 3` | `invalid` | Extra argument. |

**Verification Note**: The proof compares the function result to the contract for all `i32` values and `u8` modes. The harness will likely test boundaries. Ensure `double_free_shared_payload` returns `None` for *any* `value` outside `[-99, 99]` even if passed directly (though main prevents this, the function must be robust).

**Implementation Detail for Mode Parsing**:
To match C's acceptance of `+1` for mode:
```rust
// In main
let mode_raw = args[2].parse::<i32>().ok()?; // Accepts +1, -1, etc.
if !(0..=1).contains(&mode_raw) { return None; }
let mode = mode_raw as u8;
```
