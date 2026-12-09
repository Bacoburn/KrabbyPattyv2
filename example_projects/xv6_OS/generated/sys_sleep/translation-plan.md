**Translation Brief #1: `sys_sleep` (xv6 → Rust)**

---

**1. Control-Flow Steps (Preserve xv6 Semantics)**  
- Accept `start`, `now`, and `requested` as inputs (see §2 for types).  
- Compute elapsed ticks: `elapsed = now.wrapping_sub(start)` (u32 arithmetic).  
- Compare: `elapsed < requested as u32`.  
  - If true → return `true` (sleep should continue; still waiting).  
  - If false → return `false` (sleep complete).  
- *Note:* The C code handles process killing, lock release, and re-sleeping *outside* this function. This Rust function is pure and side-effect-free.

**2. Signature & Types**  
- `start: u32` — tick count at sleep start (same type as in C’s `ticks`).  
- `now: u32` — current tick count (same).  
- `requested: i32` — requested sleep duration (may be ≤0 in xv6).  
- `-> bool` — `true` if still sleeping (continue waiting), `false` if done.  
- *All integer widths are fixed:* `u32`, `i32` per xv6’s `int`/`uint` (32-bit x86).

**3. C Behavior to Preserve**  
- `requested < 0`: `requested as u32` wraps to a large positive value → sleep effectively infinite (until interrupted/killed externally).  
- Clock may wrap (e.g., `now < start`): `wrapping_sub` models wraparound.  
- *No process state access:* This function assumes the caller (kernel adapter) holds the clock lock, checks `proc->killed`, and handles sleeping/retry loops.  
- The function itself is a *pure comparison*; no I/O, no mutation.

**4. Bounds & Ownership Rules**  
- **Bounds:** All arguments are valid `u32`/`i32`. No overflow/underflow in computation due to `wrapping_sub`.  
- **Ownership:** Arguments are passed by value; no borrowing. Function is `pub` but side-effect free — suitable for `#[inline(always)]` if needed.  
- **Safety:** Fully `unsafe`-free; uses standard safe integer ops.

**5. Edge Cases to Check**  
| Case                     | C Behavior                         | Rust Handling                           |
|--------------------------|------------------------------------|-----------------------------------------|
| `requested == 0`         | Sleep 0 ticks → return `false`     | `0u32 < 0` → `false` (✅ correct)       |
| `requested < 0`          | Sleep forever (until killed)       | `requested as u32` → large u32 (✅)     |
| `now < start` (wrap)     | Correct elapsed via wrap           | `wrapping_sub` (✅)                     |
| `elapsed == requested`   | Sleep complete → `false`           | `a < b` is strict → `false` (✅)        |
| Large `requested`        | May exceed max `ticks`             | u32 compare still well-defined (✅)     |

**6. Responsibilities Split**  
- **This Rust function (`sys_sleep`):**  
  - Pure computation of sleep status.  
  - No locking, no process introspection, no I/O.  
- **Kernel adapter (caller):**  
  - Holds clock lock *before* calling.  
  - Checks `proc->killed` *while* still sleeping (i.e., on `sys_sleep` return `true`).  
  - Releases lock, sleeps (e.g., via `sleep` syscall), reacquires lock, calls `sys_sleep` again.  

---

**Typed Skeleton (to be filled in pass 2)**  
```rust
pub fn sys_sleep(start: u32, now: u32, requested: i32) -> bool {
    // TODO: compute and return result
}
```  
*Implementation will be provided in a second request.*
