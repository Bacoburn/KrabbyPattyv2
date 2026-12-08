**Translation Brief: `memcpy` → Rust (xv6 x86 context)**  
*Purpose: Faithful, minimal, low-level translation of xv6’s `memcpy` (which internally calls `memmove`) into Rust, preserving all observable semantics while respecting Rust’s safety guarantees where possible.*

---

### 1. **C Source Reference (xv6 style)**
```c
// kernel/mm.c or similar
void*
memcpy(void *dst, const void *src, size_t n)
{
  memmove(dst, src, n);
  return dst;
}
```
- **Behavior**: Copies `n` bytes from `src` to `dst`.  
- **Overlap**: *Not* guaranteed safe (xv6 relies on `memmove` internally, which *is* safe), but contractually *does not promise* overlap safety—only `memmove` does.  
- **Return**: Returns `dst` (unchanged, regardless of `n`).  
- **Edge cases**: `n == 0` → still calls `memmove`, returns original `dst`.  
- **Null pointers**: *UB in C* if used (no compile-time guarantee); xv6 assumes caller satisfies invariants.

---

### 2. **Rust Signature (Exactly as Specified)**  
```rust
pub fn memcpy<T>(
    destination: T,
    source: T,
    count: usize,
    move_bytes: impl FnOnce(T, T, usize) -> T,
) -> T
```
- **Generic `T`**: Abstract pointer/region handle (e.g., `*mut u8`, `*const u8`, or a custom safe wrapper).
- **`count: usize`**: Exact byte count (C `size_t` ≈ `usize` on x86_64).
- **`move_bytes`**: The core copy primitive — *must* implement overlap-safe semantics (since xv6’s `memcpy` delegates to `memmove`).
- **Call contract**:
  - **Always** invoke `move_bytes(destination, source, count)`, even if `count == 0`.
  - **Do not** mutate inputs before or after calling `move_bytes`.
  - **Return** exactly what `move_bytes` returns, unchanged.

---

### 3. **Control-Flow Steps**

| Step | Action | Responsibility |
|------|--------|----------------|
| 1 | Receive `destination`, `source`, `count`, `move_bytes`. | Function entry (adapter) |
| 2 | **Unconditionally** call `move_bytes(destination, source, count)`. | `memcpy` logic (generated function) |
| 3 | Store result of call in a local (to avoid duplicate calls). | Generated function |
| 4 | Return the stored result. | Generated function |

> ✅ No early exits, no branches based on `count` (even `count == 0` must call `move_bytes`).

---

### 4. **Integer & Type Constraints**

| Item | Constraint | Justification |
|------|------------|---------------|
| `count` | `usize` | Matches C `size_t` width on x86_64 (64-bit) |
| `T` | Must be `Copy + FnOnce(...) -> T` *for the closure*, but `T` itself is opaque to `memcpy` | Rust can’t enforce pointer-like properties; caller ensures invariants |
| Return type | Exactly `T` | Matches C return type (`void*` cast to `T`) |
| Ownership of `T` | Move semantics (by-value), **not** borrowing | `move_bytes` takes ownership via `FnOnce` |
| Lifetime | None — `T` is moved into and out of the function | No reference escaping |

---

### 5. **Behavioral Preservation (C → Rust)**

| C behavior | Rust translation requirement |
|------------|------------------------------|
| Calls `memmove` unconditionally | `move_bytes` **must** be called unconditionally |
| Returns original `dst` pointer | `move_bytes` must return the same pointer type as `destination` (e.g., `*mut u8`), possibly unchanged |
| No validation of pointers | Adapter *may* add assertions, but generated function *must not* (preserves C UB behavior) |
| `n = 0` case: calls `memmove(dst, src, 0)`, returns `dst` | `move_bytes(dst, src, 0)` must be called, and its return must equal `dst` *if* `memmove` is used |

---

### 6. **Edge Cases & Checks**

| Case | C behavior | Rust handling |
|------|------------|---------------|
| `count == 0` | `memmove` called (no copy), `dst` returned | **Must** call `move_bytes(..., 0)`. Return from `move_bytes` must be consistent with `dst` (e.g., same value) |
| Null pointers (`dst == 0`/`src == 0`) | Undefined behavior (no guard in xv6) | No checks — `move_bytes` must handle it (as C does) |
| Overlap | `memcpy` *relies* on `memmove`’s safety, but contract *does not guarantee* overlap safety (only that it delegates) | `move_bytes` must be overlap-safe (xv6 uses `memmove`) |
| Overrun (invalid memory) | UB (C) | *Not* checked by `memcpy` — `move_bytes` will fault/UB as expected |

---

### 7. **Adapter vs. Generated Function Responsibilities**

| Responsibility | Who handles? | Notes |
|----------------|--------------|-------|
| **Unconditionally calling `move_bytes` once** | Generated `memcpy` function | Core logic |
| **Ensuring `move_bytes` is overlap-safe** | `move_bytes` implementer (adapter) | e.g., uses `core::ptr::copy_nonoverlapping` or raw `memmove` binding |
| **Pointer validity checks (null/offset)** | *Adapter* may add (e.g., in test harness), **not** the generated `memcpy` | The generated function must match xv6’s *exact* UB behavior |
| **Return value fidelity** | Generated function | Must return *exactly* `move_bytes`’s result (no wrapping/unwrapping) |
| **`T`-level invariants** (e.g., alignment, `&mut` aliasing) | Adapter / caller | `T` is opaque; Rust’s type system can’t enforce memory safety — caller must guarantee |

---

### 8. **Typed Skeleton (Body to Fill in Second Pass)**

```rust
pub fn memcpy<T>(
    destination: T,
    source: T,
    count: usize,
    move_bytes: impl FnOnce(T, T, usize) -> T,
) -> T {
    // TODO: Call `move_bytes` exactly once, with original args, and return result unchanged.
    // Hint: Do NOT branch on `count`.
    unimplemented!()
}
```

> ✅ This signature and skeleton preserve the xv6 contract *exactly* while delegating memory operations to the provided `move_bytes`.
