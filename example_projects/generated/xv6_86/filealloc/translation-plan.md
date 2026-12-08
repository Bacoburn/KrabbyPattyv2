**Translation Brief: `filealloc` (C → Rust)**  
*Target: small, low-level kernel adapter layer (no OS abstractions beyond core primitives)*  

---

### 1. **Control-flow translation steps**
1. Iterate slot indices from `0` up to (but not including) `slots - 1`, in order.  
2. For each index `i`:  
   a. Call `ref_at(i)` **exactly once** to fetch the current reference count.  
   b. If the returned count equals `0`:  
      - ** Immediately stop iteration ** (do not call `ref_at` for further indices).  
      - Return `Some(i)` — this is the allocated slot.  
   c. If non-zero, continue to next index.  
3. If iteration completes with no zero-count slot found:  
   - Return `None`.  

> ✅ **Critical behavioral invariants**:  
> - The *caller* (kernel adapter) is responsible for:  
>   • Setting the reference count of the allocated slot to `1` **before** returning to users of `filealloc`.  
>   • Handling the critical section (e.g., locking/unlocking via a provided closure or in the adapter).  
> - `filealloc` itself **must not mutate** any state — it is *purely inspecting*.  
> - The `ref_at` closure may have side effects (e.g., memory read), but must be deterministic and side-effect-free *on the value observed* per call.  
> - No allocation or deallocation occurs in `filealloc`. Only selection.

---

### 2. **Typed skeleton (Rust)**  
```rust
/// Finds the first free file slot by scanning reference counts.
/// 
/// # Arguments
/// * `slots` — upper bound (exclusive) on slot indices (e.g., `NFILE`).
/// * `ref_at` — callback to read refcount at index `i`; called *at most once per index*.
/// 
/// # Behavior
/// Returns `Some(i)` for the first `i ∈ [0, slots)` with `ref_at(i) == 0`, else `None`.
/// Does *not* mutate state — the adapter must set `refcount[i] = 1` upon return.
pub fn filealloc(
    slots: usize,
    mut ref_at: impl FnMut(usize) -> i32,
) -> Option<usize> {
    // Implementation elided — generated in second pass.
}
```

---

### 3. **Integer types & bounds**  
| Role | Type | Width | Constraint | Source |
|------|------|-------|------------|--------|
| `slots` | `usize` | machine word | `0 ≤ slots ≤ NFILE` (compile-time constant) | C `NFILE` |
| `ref_at(i)` return | `i32` | 32-bit signed | `ref >= 0` (logically non-negative) | C `ref` is `char` (1 byte), but promoted to `int` → `i32` |
| Slot index | `usize` | machine word | `0 ≤ index < slots` | loop bounds |

> 📝 **Note**: In xv6, `ref` is a `char` (1 byte), but passed/used as `int`. In Rust, we *always* return `i32` to match ABI and avoid narrowing.

---

### 4. **Ownership & safety rules**  
- `filealloc` is `no_std`-compatible (no `std`).  
- `ref_at` is a mutable reference (`impl FnMut`) — it may hold internal state (e.g., buffer pointer), but **must not rely on reentrancy** (only one call per index).  
- **No unsafe code** *inside* `filealloc` — all memory safety is upheld by the adapter via `ref_at`’s correctness.  
- `Option<usize>` encodes success/failure: `Some(i)` implies *slot `i` is free and ready for allocation*; the adapter must atomically commit `refcount[i] = 1` *before* returning.

---

### 5. **Edge cases & checks to handle in generated impl**  
| Case | Behavior | Why |
|------|----------|-----|
| `slots == 0` | Return `None` immediately | Empty table — no slots to scan |
| All `ref_at(i) != 0` | Return `None` | Full table |
| `ref_at(i)` returns negative | Still treated as non-zero (since only `0` means free) | xv6 never uses negatives, but Rust code must not assume non-negativity |
| `ref_at` panics / halts | Propagate (panic halts kernel) | Not recoverable in kernel context |
| `i` overflows `usize`? | Impossible — `slots` bounds loop; Rust loop checked in debug/release |

> 🔒 **Locking note**: The C code holds `ftable.lock` across scan + mutation. In Rust:  
> - The adapter must hold the lock while calling `filealloc`, **and**  
> - Must set `refcount[index] = 1` *immediately after* receiving `Some(index)` and *before* releasing the lock.

---

### 6. **Adapter responsibilities (external to `filealloc`)**  
✅ Must happen *outside* `filealloc` (by caller):  
- Acquire lock (e.g., `acquire(&ftable.lock)`)  
- Call `filealloc`  
- On `Some(i)`:  
  - **Immediately** set `refcount[i] = 1` (in-place mutation via raw pointer or safe wrapper)  
  - Release lock  
- On `None`:  
  - Release lock  
- Ensure `ref_at` accesses correct memory (e.g., `&ftable.file[i].ref as *const _ as *const i32`)

---

**Ready for second pass**: Implement the body of `filealloc` using the above spec.
