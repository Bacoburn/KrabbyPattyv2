**Translation Brief: `popcli` — C-to-Rust Kernel Function**

**1. Purpose**  
A kernel-internal helper to restore interrupt-disable depth (a software counter), used during context switches or interrupt returns. It decrements the depth counter and optionally re-enables interrupts based on the new depth and saved state.

**2. C Source Reference (from xv6)**  
```c
// In proc.c (simplified):
void popcli(int *depth, int *saved) {
  if (*depth <= 0)
    panic("popcli");
  (*depth)--;
  if (*depth == 0 && *saved)
    sti();  // re-enable interrupts
  *saved = 0;  // consumed
}
```
*Note: xv6 actually uses `cli()`/`sti()` to control IF (Interrupt Flag). `saved` tracks whether interrupts were originally enabled before `cli()`.*

**3. Rust Signature & Contract**  
```rust
pub fn popcli(depth: i32, saved: i32) -> Option<(i32, bool)>
```
- `depth`: current interrupt-disable depth (non-negative in practice, but C accepts any `i32`)
- `saved`: boolean-like flag (0 or 1) indicating whether interrupts were enabled *before* the last `cli()`
- **Return**:
  - `None` if `depth <= 0` (precondition violation)
  - `Some((new_depth, enable))` otherwise:
    - `new_depth = depth - 1`
    - `enable = (new_depth == 0) && (saved != 0)` — *only* re-enable if depth becomes 0 *and* interrupts were originally enabled

**4. Integer & Type Rules**  
- All integers are **32-bit signed (`i32`)** — matches C `int` on x86.
- `saved` treated as a boolean: `saved != 0` ⇔ `true`, `saved == 0` ⇔ `false`.
- No mutation of inputs (Rust value semantics).

**5. Ownership & Safety**  
- **No `unsafe` needed in Rust function itself** — pure logic + no I/O.
- Actual `sti()` (x86 `sti` instruction) is *not* called here — only indicates whether it *should* be done.

**6. Edge Cases to Check (handled in Rust)**  
| Case | `depth` | `saved` | Expected Return |
|------|---------|---------|-----------------|
| Invalid (precondition fail) | ≤ 0 | any | `None` |
| Normal decrement to 0, saved=1 | 1 | 1 | `Some((0, true))` |
| Normal decrement to 0, saved=0 | 1 | 0 | `Some((0, false))` |
| Depth > 1 | ≥2 | any | `Some((depth-1, false))` |
| Depth = 0 | 0 | 0/1 | `None` |

**7. Responsibilities**  
- **Rust function**:  
  - Compute `new_depth = depth - 1`  
  - Compute `enable = (new_depth == 0) && (saved != 0)`  
  - Validate `depth > 0`  
  - Return `Option<(i32, bool)>`  

- **Kernel adapter (C caller)**:  
  - *Before calling*: check hardware IF flag (if needed)  
  - *After receiving `Some(d, e)`*:  
    - Store `d` into current CPU’s depth counter  
    - Call `if e { sti() }` to re-enable interrupts  
    - Zero out `saved` (consumed state) in its own context  

**8. Typed Skeleton (to implement in second pass)**  
```rust
pub fn popcli(depth: i32, saved: i32) -> Option<(i32, bool)> {
    // 1. Check preconditions: return None if depth <= 0
    // 2. Compute new_depth = depth - 1
    // 3. Compute enable = (new_depth == 0) && (saved != 0)
    // 4. Return Some((new_depth, enable))
}
```

✅ Ready for implementation. No memory safety concerns — fully owned `i32` parameters and result.
