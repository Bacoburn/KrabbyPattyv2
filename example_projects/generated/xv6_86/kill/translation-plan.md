**Translation Brief: `kill` Function — C-to-Rust Translation**

**1. Context & Contract Summary**  
- **Source**: xv6 x86 kernel’s `kill()` function (from `proc.c`), which scans the process table to find a process by PID and, if found, marks it for termination (setting its `killed` flag) and wakes it if sleeping (under `pht_lock`).
- **Rust Goal**: Re-implement the *scan-and-match* logic in safe Rust, delegating side effects (setting `killed`, waking) to the provided callback, while preserving exact semantics.

**2. Parameters & Signature**  
```rust
pub fn kill(
    slots: usize,                       // total number of process table slots (size of table)
    target: i32,                        // PID to find (exact match, including 0)
    mut process: impl FnMut(usize) -> (i32, bool), // callback: index → (pid, is_sleeping)
) -> Option<(usize, bool)>
```
- `slots`: `usize`, non-negative, upper bound (exclusive) for index scanning.
- `target`: `i32`, signed 32-bit PID; *must match exactly*, including `0`.
- `process`:
  - Input: `usize` index (0 ≤ index < slots).
  - Output: `(i32, bool)` — PID and sleeping flag from the *current* process table entry.
  - **Behavior**: Must be idempotent (no side effects); side effects (e.g., setting `killed`) happen *after* match, in adapter.

**3. Control-Flow Steps**  
1. Iterate `index` from `0` up to (but not including) `slots`.  
2. On each `index`, invoke `process(index)`.  
3. Compare returned PID with `target`.  
   - If equal:  
     - Capture the index and the `is_sleeping` flag.  
     - **Terminate iteration immediately**.  
4. If no match found after full scan: return `None`.  
5. If match found: return `Some((index, is_sleeping))`.  

**4. Integer Widths & Bounds**  
| Parameter / Return | Type    | Width | Bounds / Rules |  
|--------------------|---------|-------|----------------|  
| `slots`            | `usize` | ptr-width (e.g., 32/64) | ≥ 0, ≤ `usize::MAX`. Assumed valid. |  
| `index` (loop var) | `usize` | ptr-width | `0 ≤ index < slots`. |  
| `target`           | `i32`   | 32-bit | Exact match required; `i32::MIN..=i32::MAX`. |  
| `pid` (from callback) | `i32` | 32-bit | Must match `target`. |  
| `is_sleeping`      | `bool`  | 1-bit | `true` iff process was sleeping. |  
| Return `Some((usize, bool))` | `(usize, bool)` | N/A | `usize` = index, `bool` = `is_sleeping`. |  

**5. Ownership & Safety Rules**  
- `process` is passed by mutable borrow (`mut` in closure usage); Rust ensures single ownership and exclusive access.  
- **No unsafe code required** if `process` is safe and bounds-checked.  
- **Memory safety**: Assumption: `process` callback only reads from a *stable* process table; no aliasing or mutation during scan.  
- **No allocations** — `Option` return uses stack-only storage.  

**6. Edge Cases & Validation**  
| Case | Expected Behavior |  
|------|-------------------|  
| `slots == 0` | Loop not entered → `None`. |  
| `target == i32::MIN` or `i32::MAX` | Exact match allowed (C does not reject extremes). |  
| PID 0 matched | Must return index + sleeping flag (C treats 0 as valid PID). |  
| First match at index `0` | Must return immediately (no further scanning). |  
| Multiple matches | Return first (lowest index) only. |  
| Callback returns `pid` differing from process state | Behavior undefined (assumes callback is correct). |  

**7. Adapter Responsibilities (Caller’s Duty)**  
After `kill` returns `Some((idx, sleeping))`, the **kernel adapter** (caller) must:  
- Acquire the process-table lock (`pht_lock`).  
- Within lock:  
  - Set `process_table[idx].killed = true`.  
  - If `sleeping` is `true`, set `process_table[idx].state = Runnable` (or equivalent).  
- Release `pht_lock`.  
→ *This is not part of `kill`; `kill` is pure scan/match logic.*

**8. Typed Skeleton (Body Omitted)**  
```rust
pub fn kill(
    slots: usize,
    target: i32,
    mut process: impl FnMut(usize) -> (i32, bool),
) -> Option<(usize, bool)> {
    for index in 0..slots {
        // TODO: invoke process(index), match pid, return early on match
        // return Some((index, is_sleeping))
    }
    // TODO: handle no-match case
}
```

**End of Brief**  
Ready for second-pass implementation.
