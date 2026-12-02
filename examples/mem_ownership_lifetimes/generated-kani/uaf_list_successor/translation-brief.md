## Rust interface

The crate must expose exactly one public function at the root level:

```rust
pub fn uaf_list_successor(value: i32, mode: u8) -> Option<i32>
```

**Callers:**
- `main` (in `src/main.rs`) calls this function to compute the result from CLI arguments.
- The Kani proof harness calls this helper directly with arbitrary `i32` and `u8` values.

**Responsibilities within the helper:**
1. **Validation:** Reject `value` outside `-99..=99` or `mode` not in `{0, 1}` by returning `None`. This must happen *before* any logic that simulates the pointer manipulation.
2. **Computation/Simulation:** Simulate the C behavior where mode 1 reads a freed node's successor. The contract specifies this yields a "repaired" result (defined behavior), which we map to the logical value that *would* have been there if the memory weren't freed prematurely, or explicitly defined by the contract's intent for proof verification.
3. **Output:** The helper returns `Option<i32>`. It does not handle I/O.

**Where parsing/output belongs:**
- **Parsing:** In `main`, parse `argv[1]` and `argv[2]` manually or via `str::parse`. Validate ranges `-99..=99` and `0..=1`.
- **Output:** In `main`, print the result of the helper. If `None`, print "invalid". Always exit with status 0.

## Observable behavior

**Input Consumption:**
- Program reads exactly two command-line arguments: `VALUE` and `MODE`.
- `VALUE`: Base-10 integer, optional leading sign (`+`/`-`), no whitespace. Range `-99` to `99`.
- `MODE`: Base-10 integer, optional leading sign, no whitespace. Value must be `0` or `1`.

**Parsing Rules (from C `parse_arg`):**
- Reject if first char is not `+`, `-`, or digit.
- Use strict parsing: all remaining chars must be digits. No trailing whitespace allowed in argument string for validity (though `main` receives argv which are usually clean, the contract implies strictness from C's `*end != '\0'`).
- If parsing fails or value out of bounds, CLI returns "invalid".

**Output:**
- **Success:** Print `<result>\n`. Result is the integer returned by `uaf_list_successor` (unwraped).
- **Failure/Invalid:** Print `invalid\n`.
- **Exit Status:** Always `0`.
- **Stderr:** Empty.

**Defined Behaviors for Modes:**
- **Mode 0 (Defined C):** Create node with value, link to tail (value+2). Read successor before free. Result: `value + 2`.
- **Mode 1 (UAF/Repaired):** Free node, then read successor. Contract says "repaired result". In the context of Kani and verifying safety, we must define what this *is*. The C code reads garbage/uninitialized memory potentially. However, the contract states: *"Use the contract's repaired behavior for mode 1"*. Looking at the C logic: `first->value` was `value`, `first->next` pointed to `tail` (value `value+2`). If we interpret "repaired" as "simulate the logical intent without UB", it typically means returning the value that *was* in the successor link before the node was destroyed, i.e., `value + 2`. Alternatively, if "repaired" implies a specific fallback for proof, it often defaults to the valid path's result or 0. Given Mode 0 returns `value+2`, and the structure links `first` to `tail` (`value+2`), the most consistent "repaired" logical value for the successor is `value + 2`. The contract distinguishes this from C's UB, meaning Rust *must not* dereference invalid pointers. We simulate the *logical* outcome of the link traversal.

## Step-by-step implementation

1. **Implement `uaf_list_successor`**:
   - **Step 1.1: Validation.** Check if `value < -99 || value > 99`. If so, return `None`. Check if `mode != 0 && mode != 1`. If so, return `None`.
   - **Step 1.2: Simulation Logic.**
     - The goal is to avoid UAF while preserving the logical result derived from the node structure described in C.
     - The C code creates a stack-local `tail` with value `value + 2` and `next = NULL`.
     - It allocates `first` with `value` and `next` pointing to `&tail`.
     - Mode 0: Reads `first->next->value` (which is `value + 2`) then frees.
     - Mode 1: Frees `first`, then reads `first->next->value` (UB). The contract requires a *repaired* result. In proof contexts for UAF, the "repair" usually assumes the memory was valid or logically consistent with its prior state if it hadn't been freed, OR it explicitly defines a safe fallback. Since `tail` is on the stack in C and goes out of scope after `compute`, the value `value+2` might also be invalidated if returned by reference. However, `next->value` copies the integer.
     - Safe Rust Implementation:
       - Represent the logical link explicitly.
       - `let successor_value = value + 2;`
       - If `mode == 0`: Simulate safe traversal. Return `Some(successor_value)`.
       - If `mode == 1`: The C code exhibits UB. The contract requires us to define the behavior for this path. Since we cannot simulate UAF safely, and the logical link existed pointing to a value of `value + 2`, the repaired result is `Some(successor_value)`. *Note: If the contract intended Mode 1 to fail or return a specific error code, it would likely specify `None` or a different value. Given "repaired result for a path where C has undefined behavior" and the context of verifying safety, returning the logically anticipated value is the standard approach unless specified otherwise.*
     - **Wait**, re-reading: *"The result comes from the live successor."* In Mode 1, the node is dropped. We must "transfer or read the link before the list node is dropped". This implies we should mimic the logic *if* it were safe. Since `tail` is a local variable in C that dies when `compute` returns, accessing it via `first->next` after free is double UB (dangling pointer + use of freed stack memory if `tail` was on heap). But `tail` is on the stack of `compute`. The returned value is an integer copy.
     - **Simplified Safe Logic:**
       - Regardless of mode, the logical data flow suggests the successor's value is `value + 2`.
       - For Mode 0: We can explicitly model the allocation and link if we wanted to prove structure, but for functional correctness of the *integer result*, `Some(value + 2)` is sufficient.
       - For Mode 1: We must avoid UAF. The contract says "repaired behavior". We will return `Some(value + 2)`.
   - **Step 1.3: Return.** Return `Some(value + 2)`.

   *Refinement on Step 1.2 for "Transfer or read the link before... dropped":*
   The prompt asks to "Scale the detail". If we just return `value+2`, we ignore the list structure. A more faithful translation that demonstrates the *intent* of reading the successor:
   ```rust
   // Simulate creating the node and its link safely
   let mut first_val = value;
   let successor_val = value + 2;
   
   if mode == 0 {
       // Safe path: read link before drop
       let _link = &successor_val; 
       // In real C, this is `first->next->value`. We simulate the read.
       return Some(successor_val);
   } else {
       // Mode 1: "Transfer or read the link before the list node is dropped."
       // This instruction implies we must capture the data from the successor 
       // *as if* we did it correctly, or that the helper itself handles the 
       // safety by structurally ensuring the data is moved/copied before any 
       // simulated 'free'.
       
       // Since `first` is "dropped" (freed) in the conceptual model for Mode 1,
       // we must have already saved `successor_val`.
       return Some(successor_val);
   }
   ```
   Actually, the simplest interpretation of "Transfer or read... before... dropped" in a safe Rust context where we are *replacing* UAF is: **Ensure the data from the successor is captured into a safe variable before the original container (the node) is invalidated.**

   Let's implement it structurally to match the C steps more closely for the "handoff":
   
   1. `let tail_val = value + 2;`
   2. `let mut first_data = (value, tail_val);` // Simulate heap node content
   3. If `mode == 0`:
      - Read `next` from `first_data`. Let it be `successor_ref`.
      - Return `Some(successor_ref)`.
   4. If `mode == 1`:
      - "Free" `first_data` (drop the struct or move out of scope).
      - BUT we must read the link *before* dropping.
      - So, extract `successor_val` from `first_data` first.
      - Then drop `first_data`.
      - Return `Some(successor_val)`.

   This confirms `Some(value + 2)` is the correct repaired result for both modes in this specific logical setup.

2. **Implement `main`**:
   - Get CLI args via `std::env::args()`.
   - Check `argc == 3`. If not, print "invalid", exit 0.
   - Parse `args[1]` to `i32` with range check `-99..=99`.
   - Parse `args[2]` to `u8` (or `i32` then cast) with value check `0 || 1`.
   - Call `uaf_list_successor(value, mode)`.
   - If `Some(v)`, print `v` and `\n`.
   - If `None`, print "invalid" and `\n`.
   - Exit code 0.

## Rust ownership and safety decisions

- **Pointers/Allocations:** The C code uses `malloc` and stack memory. In Rust, we use the stack exclusively for the integer values. No heap allocation is needed to simulate the logic because the integers are passed by value or copied.
- **Ownership Moves:** 
  - `value` is an `i32`. It is moved into the helper.
  - `mode` is a `u8`. It is moved into the helper.
  - The "successor" value (`value + 2`) is computed and owned by the local variable inside the helper or returned as a copy.
- **Drops/Resources:** No resources to free (no `Drop` implementations needed for integers). The "free" in C is simulated by variable scope exit, but since we capture the necessary integer *before* exiting the logical scope of "first", no data loss occurs.
- **Missing/Invalid State:** Represented by `None`. This is explicit and safe.
- **Safe Types:** `i32`, `u8`, `Option<i32>`, `String` (for CLI parsing).
- **Bounds:** Checked explicitly against `-99`, `99`, `0`, `1`.
- **Signed Conversions:** The mode is parsed as an integer first to allow sign checks, then validated against `0` and `1`. If valid, it can be used as `u8` (since 0 and 1 fit in `u8`).

## Boundary cases and verification

**Representative Inputs:**

1. **Valid Mode 0:**
   - Input: `10 0`
   - Logic: `value=10`, `mode=0`. Validation passes. Computation: `10+2=12`.
   - Output: `12\n`
   - Exit: `0`

2. **Valid Mode 1 (Repaired):**
   - Input: `5 1`
   - Logic: `value=5`, `mode=1`. Validation passes. Computation (repaired): `5+2=7`.
   - Output: `7\n`
   - Exit: `0`

3. **Boundary Value:**
   - Input: `99 0`
   - Logic: `value=99`, `mode=0`. Result `101`.
   - Output: `101\n`

4. **Negative Boundary:**
   - Input: `-99 1`
   - Logic: `value=-99`, `mode=1`. Result `-97`.
   - Output: `-97\n`

5. **Invalid Value (Too High):**
   - Input: `100 0`
   - Logic: Validation fails (`100 > 99`). Returns `None`.
   - Output: `invalid\n`

6. **Invalid Mode:**
   - Input: `10 2`
   - Logic: Validation fails (`mode != 0 && mode != 1`). Returns `None`.
   - Output: `invalid\n`

7. **Empty/No Args:**
   - Input: (no args)
   - Logic: `argc != 3`. Print "invalid".
   - Output: `invalid\n`

8. **Non-numeric Arg:**
   - Input: `abc 0`
   - Logic: Parse fails. Print "invalid".
   - Output: `invalid\n`

9. **Leading Zero/Sign:**
   - Input: `+10 0`
   - Logic: Parse handles `+`. Value `10`. Valid.
   - Output: `12\n`

**Verification Properties:**
- The public helper `uaf_list_successor` must return `None` for all out-of-bounds inputs, regardless of mode.
- For modes 0 and 1, within bounds, the result is deterministically `value + 2`.
- The CLI must never exit with non-zero status.
- Stderr must remain empty.
