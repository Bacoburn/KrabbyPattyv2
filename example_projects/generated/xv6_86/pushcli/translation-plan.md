**Translation Brief: `pushcli` — C-to-Rust Kernel Function**

**Context**: This function is part of the xv6 x86 kernel’s interrupt control machinery. The C caller has already disabled interrupts (via `cli`) before invoking this Rust function. The Rust function models the core logic of pushing a CLI (clear-interrupt-flag) state onto a per-CPU stack, tracking depth and saved interrupt state.

---

### **1. Contract & semantics to preserve (C behavior)**

- **Signature (C)**:  
  ```c
  int pushcli(int *depth, int *saved, int previous);
  ```
  In the C code, `depth` and `saved` are pointers to global (per-CPU) `int` variables; `previous` is the interrupt flag value *just before* disabling (typically from `pushcli(&depth, &saved, read_eflags() & FL_IF)`).

- **Behavior**:
  - `depth` is incremented unconditionally.
  - If `*depth` was **zero before incrementing**, write `previous` to `*saved`.
  - If `*depth` was **> zero**, leave `*saved` unchanged.
  - Return the *new* `*depth` and the (now current) `*saved` value as a tuple.

- **Key invariants**:
  - `previous` is a raw `int` mask containing the `FL_IF` bit (`0x200`) *if interrupts were enabled*, or `0` otherwise.
  - `saved` stores the last *enabled* state only when depth transitions from 0 → 1. Later pushes preserve the saved state.
  - No I/O or side effects *other than* updating memory and returning — no re-enabling of interrupts (that’s done in `popcli`).
  - All integers are 32-bit (`int` in xv6 x86).

---

### **2. Rust signature & type constraints**

- **Signature**:
  ```rust
  pub fn pushcli(depth: i32, saved: i32, previous: i32) -> (i32, i32)
  ```

- **Integer widths & ranges**:
  - All parameters and return values are **32-bit signed integers** (`i32`).
  - `previous`, `depth`, `saved` must fit in `i32`. `previous` is constrained to be a subset of eflags:  
    `previous ∈ {0, 0x200}` (i.e., only bit 9, `FL_IF`, may be set).
  - `depth` ≥ 0 (logical depth, though C allows negatives; Rust enforces non-negative by design).
  - `saved` is either `0` or `0x200`, and is only updated when `depth` transitions from `0` → `1`.

- **Ownership & aliasing**:
  - `pushcli` is *value-based*: parameters are *copied in*, no pointers.  
    → *The per-CPU state mutation is handled by the **kernel adapter** (caller), not this function.*  
    - The adapter reads/writes the per-CPU `depth`/`saved` variables *before* and *after* the call, using atomic or single-CPU context guarantees.
    - This pure Rust function is **idempotent in isolation** — it returns new values, but does not mutate state.

- **Control-flow steps (Rust equivalent of C logic)**:
  1. Increment `depth`: `new_depth = depth.wrapping_add(1)`.  
     (Note: C uses `++*depth`, so overflow is undefined; Rust avoids UB by wrapping, but in practice depth is bounded small. For correctness, use `wrapping_add` to match C’s integer overflow behavior.)
  2. Determine if `depth` was zero before increment: `was_zero = (depth == 0)`.
  3. If `was_zero`, use `previous` as new `saved`; else, preserve old `saved`.
     - `new_saved = if was_zero { previous } else { saved }`.
  4. Return `(new_depth, new_saved)`.

- **Edge cases to check (by caller or test harness)**:
  - `depth == 0`: must set `saved = previous`.
  - `depth > 0`: must ignore `previous` and keep `saved`.
  - `previous` has only `0x200` bit (bit 9) possibly set — but Rust function does *not* assert; caller must ensure.
  - Deep recursion (e.g., `depth == i32::MAX`): C overflow is undefined; Rust `wrapping_add` wraps safely but depth should never approach limits.

---

### **3. Responsibilities split**

| Responsibility                      | Handled by Rust function? | Handled by kernel adapter (caller)? |
|-------------------------------------|---------------------------|-------------------------------------|
| Disabling interrupts before call    | ❌ (C already did)        | ✅                                  |
| Reading/writing per-CPU `depth` & `saved` memory | ❌ | ✅ (via `&mut` or atomic ops) |
| Passing `previous = eflags & FL_IF` | ❌ (C caller)             | ✅                                  |
| Ensuring single-CPU context (no races) | ❌ (hardware/lock context) | ✅ (via preemption disabled) |
| Integer overflow/saturation checks | ⚠️ via `wrapping_add` (safe) | ✅ (assert depth < limit in debug builds) |
| Preserving `saved` across pushes    | ✅ (via conditional logic) | N/A (pure function)                |
| Returning new depth + saved         | ✅                        | ✅ (writes to memory, if needed)    |

---

### **4. Typed skeleton (for second pass)**

```rust
/// Push CLI state: increments depth, and conditionally saves interrupt enable flag.
/// Returns (new_depth, saved_iflag).
/// 
/// Assumes:
/// - `previous` ∈ {0, 0x200}
/// - `depth` ≥ 0 (logical depth)
/// - `saved` ∈ {0, 0x200}
pub fn pushcli(depth: i32, saved: i32, previous: i32) -> (i32, i32) {
    // Compute new depth (C uses ++*depth → wrap on overflow is C-UB; use wrapping_add)
    let new_depth = depth.wrapping_add(1);

    // Determine if we're entering depth=1 (i.e., depth was zero)
    let was_zero = depth == 0;

    // Save `previous` only on first push; otherwise preserve
    let new_saved = if was_zero {
        previous
    } else {
        saved
    };

    // Ensure invariants (optional: for debug builds)
    debug_assert!(previous == 0 || previous == 0x200);
    debug_assert!(new_saved == 0 || new_saved == 0x200);

    (new_depth, new_saved)
}
```

---

✅ **Ready for second request**: Provide implementation body (or verification of correctness), or next function (e.g., `popcli`).
