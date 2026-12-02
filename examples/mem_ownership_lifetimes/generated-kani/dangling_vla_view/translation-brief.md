## Rust interface

The crate root must expose the following public function:

```rust
pub fn dangling_vla_view(value: i32, mode: u8) -> Option<i32>
```

**Call Site:** `main` in `src/main.rs` calls this helper after parsing command-line arguments. It prints the `Option<i32>` result according to the formatting rules below.

**Responsibilities:**
1.  **Validation:** The helper must reject values outside `-99..=99` and modes other than `0` or `1` by returning `None`. This ensures safe behavior for Kani proofs which may pass arbitrary inputs.
2.  **Computation:** Perform the arithmetic defined in the contract.
3.  **Safety/Semantics:** 
    *   For `mode == 0`, it must compute `saved = work[length - 1]` and return that value via a safe reference to `saved`.
    *   For `mode == 1`, it must replicate the *undefined behavior* outcome of the C code. In the C code, `last` points to `&work[length - 1]` after the VLA `work` goes out of scope (stack use-after-free). The contract specifies a "repaired result" for this path: **keep an owned buffer alive**. Therefore, for `mode == 1`, we must allocate storage that persists beyond the computation block to hold the final value, returning it safely.

## Observable behavior

**Input Parsing:**
*   Source: Command-line arguments `argv[1]` (value) and `argv[2]` (mode).
*   Format: Base-10 integers, optional leading `+` or `-`, no whitespace.
*   Validation Range: 
    *   `value`: `[-99, 99]`
    *   `mode`: `[0, 1]`
*   Error Condition: If `argc != 3`, parsing fails, range checks fail, or trailing characters exist in the input string, print `invalid\n`.

**Output:**
*   Success (valid args): Print the computed integer followed by `\n`.
*   Failure (invalid args OR `dangling_vla_view` returns `None`): Print `invalid\n`.
*   Exit Status: Always `0`.
*   Stderr: Empty.

**Computation Logic:**
Let `v = value`, `m = mode`.
1.  Calculate `len = 1 + (abs(v) % 4)`. Note: `abs(v)` is unsigned magnitude, but in Rust `i32::abs()` returns `u32` (for negative min it panics/wraps, but range -99..99 is safe).
2.  Compute `core_val = v - len` (cast `len` to `i32`).
3.  **Mode 0**: Store `core_val` in a local variable (`saved`) and return `Some(core_val)`. This corresponds to C path where data is copied from stack to `saved`.
4.  **Mode 1**: The C code returns `*last` where `last` points to a VLA element that has been freed. The contract requires a "repaired result" by keeping an owned buffer alive. Allocate a heap buffer (e.g., `Box<i32>` or `Vec<i32>`) initialized with `core_val`, and return `Some(*box_ref)` (or simply unbox it into the `Option` if we treat the allocation as the "surviving" entity, but since we must return an `i32`, we move the value out of the heap allocation before dropping it, effectively simulating a safe capture of the dangling pointer's content).

## Step-by-step implementation

1.  **CLI Argument Parsing (`main`):**
    *   Check `std::env::args().count()`. If not exactly 3 (excluding program name), print `invalid\n` and exit 0.
    *   Parse `argv[1]` as `i32` using `str::parse::<i32>()`. If error, print `invalid\n` and exit 0.
    *   Parse `argv[2]` as `u8` using `str::parse::<u8>()`. If error, print `invalid\n` and exit 0.
    *   Validate range:
        *   `if value < -99 || value > 99 { print invalid; exit 0 }`
        *   `if mode != 0 && mode != 1 { print invalid; exit 0 }`

2.  **Helper Invocation:**
    *   Call `let result = dangling_vla_view(value, mode);`

3.  **Helper Implementation (`dangling_vla_view`):**
    *   **Input Validation:**
        ```rust
        if value < -99 || value > 99 { return None; }
        if mode != 0 && mode != 1 { return None; }
        ```
    *   **Calculation Constants:**
        *   `let abs_val = value.unsigned_abs();` (Safe because value is in -99..99)
        *   `let length_usize = 1 + (abs_val % 4);`
        *   `let len_i32 = length_usize as i32;`
        *   `let core_val: i32 = value - len_i32;`

    *   **Mode Branching:**
        *   **If `mode == 0`:**
            ```rust
            // Simulate: int saved = work[length-1]; 
            // Copy the last item before the array drops.
            let saved = core_val; 
            return Some(saved);
            ```
        *   **If `mode == 1`:**
            ```rust
            // Simulate: last = &work[length - 1]; (Dangling)
            // Contract Requirement: "keep an owned buffer alive through the read."
            
            // Allocate heap storage to preserve the value that would have been 
            // accessed via the dangling pointer.
            let mut buffer = Box::new(core_val);
            
            // In C, *last is read. We replicate reading the value from the 
            // location 'last' pointed to. Since we must return Option<i32>,
            // we take ownership of the value out of the box (or read it)
            // and drop the box. The key is the allocation survived the VLA scope.
            let recovered_value = *buffer;
            
            return Some(recovered_value);
            ```

4.  **Output (`main`):**
    *   `match result { Some(val) => println!("{}", val), None => println!("invalid") }`
    *   `std::process::exit(0)`

## Rust ownership and safety decisions

1.  **Stack vs Heap for Mode 1:**
    *   The C source for mode 1 involves reading from a stack address (`&work[length-1]`) after the VLA scope ends. This is Undefined Behavior (use-after-free).
    *   To implement the "repaired result" safely while adhering to the contract's instruction to "keep an owned buffer alive," we use `Box<i32>` (or `Vec`). `Box` allocates on the heap. By placing the value in a `Box` inside the scope, and then moving/out-of-boxing the value *after* the logical "scope" of the simulation but before the function ends (or simply returning the unboxed value), we ensure no dangling pointer exists. The "alive buffer" concept maps to ensuring the data is not merely on the stack frame that will be popped; it must be in stable storage (heap) or moved directly into the return type.
    *   Since `dangling_vla_view` returns `i32` (value semantic), we cannot return a reference. We must extract the value. The "safety" comes from ensuring the memory holding the value is valid at the time of extraction.

2.  **Type Conversions:**
    *   `abs(value)` in C handles `int`. In Rust, `i32::unsigned_abs()` is preferred for `-99..=99` to avoid `i32::MIN` issues (though irrelevant here due to range check). It returns `u32`.
    *   Arithmetic `value - length`: `length_usize` must be cast to `i32` before subtraction to match C's `int` arithmetic and prevent type errors.

3.  **Error Representation:**
    *   `None` is used for invalid inputs within the helper, allowing the CLI layer to distinguish between a valid computation that conceptually failed (none) vs invalid syntax/range (also none). The contract requires printing `invalid` for both cases in CLI context, so this is acceptable.

## Boundary cases and verification

1.  **Value Limits:**
    *   Input `-99`, Mode `0`: `abs(99)%4 = 3`. `len = 4`. `core_val = -99 - 4 = -103`. Returns `Some(-103)`.
    *   Input `99`, Mode `1`: `abs(99)%4 = 3`. `len = 4`. `core_val = 99 - 4 = 95`. Box allocation holds `95`. Returns `Some(95)`.
    *   Input `-100`: Rejects as `< -99`. Prints `invalid`.
    *   Input `100`: Rejects as `> 99`. Prints `invalid`.

2.  **Mode Limits:**
    *   Mode `0`: Uses local stack copy simulation.
    *   Mode `1`: Uses heap allocation simulation.
    *   Mode `2` or `u8::MAX`: Rejects in helper. CLI prints `invalid`.
    *   Mode `-1` (parsed as large u8 if signed string? No, parse fails). If parsed as `u8`, `0xFF` is not 0 or 1. Rejects.

3.  **Input String Edge Cases:**
    *   `" +99 0"`: `parse` fails on leading space (unless trimmed, but contract says "no whitespace"). C code `strtol` skips leading whitespace? No, `strtol` skips whitespace only if the pointer is advanced, but `parse_arg` in C checks `*text != '+' && ...`. The C code `strtol` *does* skip whitespace. However, the prompt says "no whitespace" for the Rust contract arguments. We must follow the Rust contract: "optional leading sign and no whitespace". So `parse::<i32>()` is stricter than C's `strtol` regarding spaces if the input has them. The contract implies strict parsing matching the text description.

4.  **Mode 1 Safety Verification:**
    *   Verify that for `mode == 1`, no reference to a stack variable (`&core_val`) is leaked or returned. The value must be copied out of the temporary storage (Box) before any potential scope exit logic, or simply returned as a primitive. The Box ensures the allocation exists independently of the current stack frame, satisfying the "owned buffer alive" requirement conceptually, even though we immediately unbox it to return `i32`.

5.  **Verifier Behavior:**
    *   Kani calls `dangling_vla_view` with arbitrary `i32/u8`. The validation checks (`value < -99...`) prevent out-of-bounds or invalid state assumptions in the proof, ensuring the function is total and safe for all inputs by returning `None` for invalid ones.
