**Translation Brief #1: `kvmalloc` → Rust**

**Context**: A small C-to-Rust translation pass for the xv6 x86 kernel. This brief covers *only* the `kvmalloc` function signature and semantics, as specified in the C contract and user request. No full implementation is given—only a typed skeleton and precise control-flow/ownership rules.

---

### **1. C Source & Contract (Reference)**  
The C function signature and behavior (as implied by user description and xv6 conventions):

```c
// In C (x86-specific kernel header / memory.c):
extern void kvmalloc(void (*allocate)(void*), void (*install)(void*), void (*activate)(void));
```

- `allocate` is called **once**, and may return `NULL` (i.e., allocation failure).
- The result of `allocate()` is passed *unchanged* (including `NULL`) to `install`.
- `install` is called **once**, *after* `allocate`, *with the same pointer*.
- `activate` is called **once**, *after* `install` — regardless of `install`’s argument (even if `NULL`).
- Control flow order is strictly: `allocate()` → `install(result)` → `activate()`.
- No error handling (e.g., panic on `NULL`) — the caller (C) handles null-checking.
- C owns CR3 and the kernel page-directory pointer; Rust must *not* modify CR3 unless explicitly delegated.

---

### **2. Rust Translation Requirements**

#### **2.1 Signature**
```rust
pub fn kvmalloc<T: 'static>(
    allocate: impl FnOnce() -> T,
    install: impl FnOnce(T),
    activate: impl FnOnce(),
)
```
- `T` is an opaque, unannotated type (may be `*mut PageDir`, `*mut c_void`, `()`, or any `#[repr(C)]` type).
- `T: 'static` ensures closure captures and `T` values outlive the call (no lifetime leakage).
- No explicit `unsafe` needed *inside* the function body, assuming caller-supplied closures are safe.

#### **2.2 Control-Flow Steps (Exact Order)**  
1. **`allocate()`**  
   - Call exactly once.  
   - Capture the result (even if `NULL`-equivalent for `T = *mut _`).  
   - Do *not* inspect or mutate `T` before passing to `install`.

2. **`install(result_from_allocate)`**  
   - Call exactly once, *after* `allocate` completes.  
   - Pass the *exact same value* returned by `allocate()` — no cloning, no conversion.  
   - Even if `T` represents a null pointer (e.g., `0x0`), call `install` unconditionally.

3. **`activate()`**  
   - Call exactly once, *after* `install` completes.  
   - Executed unconditionally — *even if `install` panics or returns* (but see Edge Cases).  
   - **Note**: Rust panics abort the process; C expects no recovery from kernel allocation failures.

#### **2.3 Ownership & Bounds Rules**
- `allocate` yields `T`, which is **moved** (not copied/cloned) into `install`.
- After `install(T)`, `T` is consumed — no further use of the value.
- `activate` consumes nothing.
- **No heap allocations** implied: `T` may be raw pointer, integer, or struct — all are stack-passed or move-optimized.
- Memory model: `T` is **not owned by Rust** unless it is a Rust-allocated type (e.g., `Box`). xv6 kernel owns physical/virtual mappings; Rust must not free/release `T` unless explicitly designed to.

#### **2.4 Edge Cases to Check**
| Case | Behavior | Handling in Rust |
|------|----------|------------------|
| `allocate()` returns `NULL`-equivalent (e.g., `0`, `ptr::null()`) | `install(NULL)` called | No special handling needed — pass through |
| `allocate()` panics | `install` and `activate` **not called** | Acceptable — panic aborts kernel |
| `install(T)` panics | `activate()` **not called** | Acceptable — panic aborts kernel |
| `activate()` panics | Stack unwinding occurs | Acceptable |
| `T` is a zero-sized type (`()`) | `allocate()` may be side-effect only | Still call all 3 functions in order |

> ⚠️ **Note**: If `install` or `activate` are `unsafe`, caller is responsible for ensuring safety. The `kvmalloc` wrapper itself is safe (but may call `unsafe` code internally *if needed* — see Skeleton).

#### **2.5 Responsibilities**
- **Kernel adapter (C side)**:  
  - Manages CR3, page directory, physical memory allocator.  
  - Supplies `allocate`/`install` closures that interact with xv6 MMU state.  
  - Handles null-pointer semantics (e.g., skip installation on `NULL`).  

- **Generated Rust function (`kvmalloc`)**:  
  - Enforces *order*: `allocate` → `install` → `activate`.  
  - Ensures *exact once-per-call* semantics.  
  - Preserves value identity (no mutation, cloning, or reinterpretation).  
  - Must not modify CR3, page tables, or physical memory *unless* `T` and closures explicitly do so.

---

### **3. Typed Skeleton (Body Left for Pass #2)**

```rust
use core::mem::{self, MaybeUninit};

pub fn kvmalloc<T: 'static>(
    allocate: impl FnOnce() -> T,
    install: impl FnOnce(T),
    activate: impl FnOnce(),
) {
    // TODO (Pass #2): Implement exact control flow:
    // 1. Call allocate, capture value
    // 2. Call install with captured value
    // 3. Call activate
    // No branches, no early exits.
}
```

> ✅ **No unsafe block** in signature — assume closures handle unsafety.  
> ✅ **No `T` inspection** — treat as opaque.  
> ✅ **No CR3 manipulation** — left to closures.

---

**Next step**: When requested, generate the body of `kvmalloc` *and* the x86-specific C glue if needed (e.g., how `allocate` maps to `kmalloc`, how `install` updates CR3).
