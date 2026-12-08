**Translation Brief for `sched` (C-to-Rust Kernel Wrapper)**  
*Target: Safe Rust wrapper over low-level xv6 kernel logic (x86-64 or x86-32), preserving semantics while enforcing Rust safety.*

---

### 1. **C Behavior to Preserve**
- `sched()` is a *kernel-level* function (no heap, no unwinding, no panics in release).
- It performs a sequence of **guard checks** in strict order.
- Returns an **`int` (i32)** indicating the *first failing check*:
  - `1`: `holds_table` is false → **skip all callbacks**.
  - `2`: `holds_table` is true, but `depth()` ≠ `1`.
  - `3`: `holds_table && depth() == 1`, but `running()` returns `true`.
  - `4`: `holds_table && depth() == 1 && !running()`, but `interrupts()` returns `true`.
  - `0`: All checks pass (normal path).
- **Short-circuiting is mandatory**: evaluation stops after first failure.  
- **No side effects** from callbacks are required, but *if* called, they are assumed idempotent and side-effect-free (as in xv6, where `depth` is usually `cpuid()` or similar).

> Note: In xv6, a nonzero return from `sched()` triggers a panic/panic-like behavior; in Rust, this must be made explicit via `#[cold]`, `#[inline(never)]`, and possibly `crate::panic!()` or `core::hint::unreachable_unchecked()`, *but not here*—see ownership rules.

---

### 2. **Rust Signature & Type Constraints**
```rust
pub fn sched(
    holds_table: bool,
    depth: impl FnOnce() -> i32,
    running: impl FnOnce() -> bool,
    interrupts: impl FnOnce() -> bool,
) -> i32
```
- **No `unsafe`** in the signature — *wrapper is safe*.
- **Return type**: `i32` (C `int` on x86 is always 32-bit).
- **No heap allocation**, no dynamic dispatch — all `impl FnOnce` are monomorphized and inlined.
- **No panics allowed** in release build (kernel context); panics in debug may be `eprintln!()`-like with `rprintln!()`, but must not unwind.

---

### 3. **Bounds, Safety & Ownership Rules**
| Aspect | Rule |
|--------|------|
| **Callback arguments** | Must be called **at most once** (`FnOnce`), and only if `holds_table == true`. |
| **Callback evaluation** | All called lazily (no提前 evaluation). |
| **Integer range** | `depth()` result is *assumed* to be in `i32` range; no overflow checks needed (C assumes valid output). |
| **Panic semantics** | `sched()` **must never panic** (even in debug). Panics in the *call stack beneath* should be caught or never occur (xv6 uses `panic` which halts CPU). So: in Rust kernel, `panic` is mapped to `cli; hlt; loop {}`. This is handled by the **adapter**, *not* the generated function body. |
| **Ownership transfer** | All closures are consumed; no move-after-use errors. |
| **No aliasing or mutation** | Closures must not mutate external state — enforced by `FnOnce` + kernel discipline (no `&mut` in callbacks). |

---

### 4. **Control-Flow Steps (Ordered Execution)**
Numbered below — each step must be implemented *exactly* in order, short-circuiting:

1. **Check `holds_table` first**  
   - If `false` → `return 1;`  
   - If `true` → proceed to step 2.

2. **Call `depth()`**  
   - Let `d = depth()`.  
   - If `d != 1` → `return 2;`  
   - If `d == 1` → proceed to step 3.

3. **Call `running()`**  
   - If `running()` → `return 3;`  
   - If `!running()` → proceed to step 4.

4. **Call `interrupts()`**  
   - If `interrupts()` → `return 4;`  
   - If `!interrupts()` → proceed to step 5.

5. **Success**  
   - Return `0`.

> **Critical**: No branch may be reordered. Compiler *may* reorder *within* a path, but control flow must mirror C.

---

### 5. **Adapter Responsibilities (Outside `sched` body)**
- **Runtime environment**:  
  - `cli`/`sti` (disable/enable interrupts) before/after critical section — *handled by caller of `sched`*.  
  - `sched` itself assumes interrupts are already disabled (as in xv6 `sched()`).  
- **Panic handling**:  
  - If `panic!()` is triggered *inside any callback*, adapter must map it to halting (`cli; hlt`) — *not* Rust’s `eh_personality`.  
  - Adapter must ensure `sched` is `#[no_mangle]`, `#[export_name = "sched"]`, `#[inline(never)]`, `#[cold]` on error branches.  
- **Linkage**: `extern "C"` not needed in Rust if `#[no_mangle]` + `#[export_name]` is used to match C symbol.

---

### 6. **Edge Cases to Check**
- `depth()` returns `0`, `2`, `i32::MIN`, `i32::MAX` → all valid, but `!= 1` triggers `2`.
- `running()` or `interrupts()` may be `true`/`false` unpredictably — logic is deterministic.
- `holds_table == true`, `depth() == 1`, `running() == false`, `interrupts() == false` → `0`.
- Callbacks must not be called if `holds_table == false`.  
- **No double-call**: `FnOnce` ensures at most one call per callback.

---

### 7. **Typed Skeleton (Body Left for Second Pass)**

```rust
// Adapter-provided: linkage & panic wiring (do not edit)
#[export_name = "sched"]
#[inline(never)]
#[cold]
pub extern "C" fn sched_wrapper(
    holds_table: bool,
    depth: extern "C" fn() -> i32,
    running: extern "C" fn() -> bool,
    interrupts: extern "C" fn() -> bool,
) -> i32 {
    // TODO: convert extern "C" fn pointers to Rust closures via `|_| ...`
    // or re-define wrapper to accept FnOnce (see note below)
    unimplemented!("See note in second pass")
}

// OR, if accepting `impl FnOnce` directly (preferred):
// #[no_mangle] pub extern "C" fn sched( ... ) -> i32 { ... }
// but impl FnOnce cannot be FFI — so adapter must provide:
//   - A Rust-internal version (`sched_rust`) with `impl FnOnce`, and
//   - A C-callable trampoline (`sched`) that lifts extern "C" fn ptrs.

// For now: Rust-level wrapper (internal), body omitted:
pub fn sched(
    holds_table: bool,
    depth: impl FnOnce() -> i32,
    running: impl FnOnce() -> bool,
    interrupts: impl FnOnce() -> bool,
) -> i32 {
    // TODO: implement control-flow sequence per above
    unimplemented!()
}
```

> **Note for second pass**:  
> - Use `#[inline(never)]` on error paths (`return 1..4`) to guide cold code placement.  
> - Consider `debug_assert!(...)` for `depth() == 1` in debug builds (xv6 asserts).  
> - In release, omit `debug_assert!`; only keep runtime checks.  
> - If using `impl FnOnce`, *do not* clone/move callbacks after capture — use `let d = depth();` once.

--- 

Ready for second-pass implementation.
