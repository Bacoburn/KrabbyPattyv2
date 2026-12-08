**Translation Brief #1: `recover_from_log` (C → Rust)**  
*Context: xv6 x86 kernel, memory-safe translation of log recovery logic.*

---

### 1. **High-Level Behavior to Preserve**
- Executes a *fixed sequence* of 5 `LogAction`s in order:  
  `ReadHead → InstallTrans → ClearCount → WriteHead → Stop`.
- `recover_from_log` is **purely declarative**: it returns the *plan*, not the execution.
- The **kernel adapter** (not this function) executes the plan and performs I/O.
- The plan reflects the *intended sequence* of the C code, not its exact control flow (e.g., no early returns — C never returns, Rust returns a static list).

---

### 2. **Exact `LogAction` Variant Semantics**
| Variant        | Purpose                                                                 | Parameters                     |
|----------------|-------------------------------------------------------------------------|--------------------------------|
| `ReadHead`     | Schedule reading log header from disk.                                   | None                           |
| `InstallTrans` | Replay committed transactions *if* `log.lh.n > 0`; no-op otherwise.     | `u32` (transaction count `n`) |
| `ClearCount`   | Reset `log.lh.n = 0` *in memory only* (no I/O).                         | None                           |
| `WriteHead`    | Persist cleared header to disk.                                          | None                           |
| `Stop`         | Terminate the plan.                                                      | None                           |

- `log.lh.n` is `u32` (xv6 `log.h.n` is `int` → C `int` is 32-bit here per xv6’s `buf.h`, `log.h`).
- `InstallTrans` **must not read `n` before `ReadHead`** in execution, but in Rust we encode it as *data*.

---

### 3. **Rust Signature & Types**
```rust
pub fn recover_from_log() -> [LogAction; 5]
```
- **Return type**: `[LogAction; 5]` (fixed-size array — compile-time guarantee).
- **No `unsafe`** required *in this function* (assumes `LogAction` is safe and `log` is accessible to the caller).
- **No I/O**, no `Result`, no panics — returns a plan.

---

### 4. **Ownership & Bounds Rules**
- `log` (global or injected) is *mutably borrowed* by the adapter during plan execution, but this function only **reads `log.lh.n`** during plan *construction* (see edge cases).
- `LogAction::InstallTrans` carries the **statically known value** of `log.lh.n` *as it was at the start of the function* (i.e., before `ClearCount`).
- Array length `5` is *compile-time fixed*; violating it would be a type error.

---

### 5. **C Behavior Mapping (Edge Cases)**
| C Statement              | Rust Translation Logic                                                                 |
|--------------------------|----------------------------------------------------------------------------------------|
| `read_head();`           | Emit `LogAction::ReadHead`.                                                            |
| `install_trans();`       | Emit `LogAction::InstallTrans(log.lh.n)`. **Crucially**: read `log.lh.n` *before* mutating it. |
| `log.lh.n = 0;`          | Emit `LogAction::ClearCount`.                                                          |
| `write_head();`          | Emit `LogAction::WriteHead`.                                                           |
| `}` (function end)       | Emit `LogAction::Stop`.                                                                |

- **Edge Case: Empty log** (`log.lh.n == 0`):  
  `InstallTrans` *does nothing* (adapter checks count), but the action *still appears* in the plan (same as C calls it unconditionally).

---

### 6. **Responsibilities**
| Component               | Responsibility                                  |
|-------------------------|------------------------------------------------|
| **`recover_from_log`**  | Return `[LogAction; 5]` with *exact 5 actions*, capturing `log.lh.n` value *before* clearing. |
| **Kernel Adapter**      | Execute the actions *in order*, perform disk I/O, update `log.lh.n` in memory on `ClearCount`, etc. |

---

### 7. **Typed Skeleton (for next pass)**
```rust
use super::LogAction;

pub fn recover_from_log() -> [LogAction; 5] {
    // TODO: read log.lh.n (from global `log` or parameter) into a local
    //       to pass to InstallTrans *before* clearing.

    // FIXME: placeholder values — replace with actual values
    [
        LogAction::ReadHead,
        LogAction::InstallTrans(0),  // <-- MUST BE log.lh.n as of *before* ClearCount
        LogAction::ClearCount,
        LogAction::WriteHead,
        LogAction::Stop,
    ]
}
```

---

✅ **Next Pass Instructions**:  
1. Substitute `0` in `InstallTrans` with the actual `log.lh.n` value *captured before any mutation*.  
2. Ensure `log` is reachable (via `unsafe extern "C"` static if needed).  
3. No I/O, no panics, no conditional branches — *strict 5-element array*.
