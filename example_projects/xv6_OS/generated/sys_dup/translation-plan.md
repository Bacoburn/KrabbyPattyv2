**Translation Brief #1: `sys_dup` (xv6 x86 → Rust)**  
*Control-flow, safety, and contract specification for kernel adapter translation*

---

### 1. **Purpose & Contract**
Implement `sys_dup` as a Rust function with **exact behavioral equivalence** to the xv6 C routine, preserving:
- **Descriptor allocation semantics** (returning `-1` on failure, `0+` on success)
- **Error handling**: If allocation fails (negative return), abort early (no `retain`)
- **Reference counting**: One successful allocation → exactly one `retain()` call (simulating `filedup`)
- **No side effects on failure path** (i.e., no allocation state mutation if `allocate` fails)

---

### 2. **Function Signature**
```rust
pub fn sys_dup(
    allocate: impl FnOnce() -> i32,
    retain: impl FnOnce(),
) -> i32
```
- All integer types: `i32` (C `int` on x86 is 32-bit signed)
- `allocate`: Returns new file descriptor (≥0 on success, `<0` on failure)
- `retain`: Must be called **only** if `allocate` succeeds (≥0 return)

---

### 3. **Control-Flow Steps (Ordered)**  
| Step | Action | Guarantees | Error Handling |
|------|--------|------------|----------------|
| 1 | Invoke `allocate()` exactly once | May be called only here | — |
| 2 | Check returned value `fd` | Type: `i32` | If `fd < 0`, return `-1` immediately — **do not** invoke `retain` |
| 3 | If `fd >= 0`, invoke `retain()` exactly once | Called **once per success** | No further actions after `retain()` |
| 4 | Return `fd` | Includes `0` as valid descriptor | Must preserve full range `0..i32::MAX` |

> **Edge Cases to Handle**  
> - `allocate()` returning `i32::MIN..-1` → treat as error (→ return `-1`)  
> - `allocate()` returning `0` → valid, **not** an error  
> - `retain()` may panic (kernel panic behavior is acceptable if unsafe invariant violated, but *not* required by this contract)  
> - Neither `allocate` nor `retain` may be called more than once

---

### 4. **Ownership & Safety Rules**
| Concern | Responsibility |
|---------|----------------|
| **Memory safety** | Pure function logic; no raw pointers involved in this layer |
| **Descriptor validity** | Assumed valid by caller (C `argfd` already validated source fd) |
| **Resource accounting** | `retain()` must match `filedup(f)` side-effect semantics (i.e., increment refcount) |
| **Error propagation** | Return value encoding (C: `-1` = error; Rust: same) |

> ✅ **Adapter responsibility**: Ensure `allocate`/`retain` closure contracts are respected (call count, order, error branching)  
> ❌ **Not the adapter's responsibility**: Actual file descriptor table logic, refcounting, or allocation — those are captured in `allocate`/`retain`

---

### 5. **Typed Skeleton (Body Omitted)**
```rust
pub fn sys_dup(
    allocate: impl FnOnce() -> i32,
    retain: impl FnOnce(),
) -> i32 {
    // TODO: Fill in per control-flow above
}
```

---

### 6. **Expected Rust Implementation Skeleton (for future pass)**
```rust
pub fn sys_dup(
    allocate: impl FnOnce() -> i32,
    retain: impl FnOnce(),
) -> i32 {
    let fd = allocate();
    if fd < 0 {
        return -1;
    }
    retain();
    fd
}
```
*Note: The above is illustrative — do **not** commit it. We will refine this in the next pass with assertions, debug checks, or unsafe if needed.*

--- 

Proceed to the next request to supply the implementation body.
