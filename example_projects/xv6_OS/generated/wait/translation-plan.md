**Translation Brief #1: `wait` Function (C-to-Rust Kernel Interface)**

---

**1. Contract & Purpose**  
Implement the `wait` system call logic for an xv6-like kernel, translated to Rust with strict safety and correctness guarantees. The function polls child process slots to find an exited child; if none, it decides whether to sleep (i.e., return `-1`) or return `-2` for error/abort (e.g., no live children *and* killed state).

**2. Control-Flow Steps**  
1. Iterate `idx` from `0` to `slots - 1` (ascending).  
2. For each `idx`, invoke `callback(idx)` to query child status.  
   - `None` → slot not a child (skip).  
   - `Some(false)` → child is *live* (non-exited, non-terminated).  
   - `Some(true)` → child has *exited* — return `idx as i32` *immediately* (even if `killed`).  
3. If loop finishes with no `Some(true)`:  
   - Check if *any* live child exists (i.e., `callback` returned `Some(false)` at least once).  
   - If **yes** and `killed == false` → return `-1` (sleep).  
   - Otherwise (i.e., no live children or `killed == true`) → return `-2`.  

> **Note**: Must *not* assume early `None` implies end of children; iterate all `0..slots`.  

**3. Rust Signature & Constraints**  
```rust
pub fn wait(
    slots: usize,                  // total process-table slots (uint32_t in C)
    killed: bool,                  // bool (C: int, but only 0/1 used)
    mut child: impl FnMut(usize) -> Option<bool>, // callback per slot
) -> i32
```
- **Integer widths**:  
  - `slots`: `usize` (matches C `int` on target, but *conceptually* `uint32_t` → `u32`), but use `usize` for indexing.  
  - Return type: `i32` (matches xv6 `wait`’s `int` on 32-bit x86).  
- **Bounds & Safety**:  
  - `child(idx)` is only called for `idx < slots`; caller must enforce this.  
  - `Option<bool>` encodes 3 states: `None` = no child, `Some(false)` = live, `Some(true)` = exited.  
  - **No unsafe code allowed** in `wait` body — relies on callback contract.  
- **Ownership**:  
  - `child` is `FnMut`, mutable borrow only.  
  - No allocations, no blocking in Rust — the *kernel adapter* handles sleep/cleanup after this returns.  

**4. C Behavior to Preserve**  
| C condition | Rust return | Notes |
|-------------|-------------|-------|
| Any `Some(true)` at `idx` → return `idx` | `idx as i32` | First (lowest `idx`) exited child |
| No `Some(true)`, ≥1 `Some(false)`, `!killed` | `-1` | Sleep (caller handles sleep) |
| No `Some(true)`, no live children | `-2` | No children to wait for |
| No `Some(true)`, `killed` (and possibly live children exist) | `-2` | Parent killed — abort wait |

**5. Edge Cases to Handle**  
- `slots == 0` → skip loop, check live children (none), return `-2`.  
- All slots `None` → no children → return `-2`.  
- `killed == true`, but `Some(true)` occurs → still return `idx` (exit priority).  
- Callback panics → not recoverable (caller must use `catch_unwind` or avoid panic inside).  
- **Never** short-circuit on `None` — must scan all `0..slots`.

**6. Responsibilities**  
| Component | Responsibility |
|-----------|----------------|
| **`wait` function** | Scan slots, call `child`, implement logic, return `i32` |
| **Caller (kernel adapter)** | Holds process-table lock, interprets return, performs `sleep`/`exit`/`release` |

---

**Typed Skeleton (Body Left for Second Pass)**  
```rust
pub fn wait(
    slots: usize,
    killed: bool,
    mut child: impl FnMut(usize) -> Option<bool>,
) -> i32 {
    // TODO: Implement scan loop with early-exit on Some(true)
    // TODO: Track live-child presence for final decision
    // TODO: Return as specified
    unreachable!()
}
```
