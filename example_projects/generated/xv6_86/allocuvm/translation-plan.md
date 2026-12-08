**Translation Brief for `allocuvm` (C → Rust)**  
*Target: x86 (32-bit) kernel, no heap allocation, no unsafe in public API.*

---

**1. Function Contract Summary**  
- **Public signature**:  
  `pub fn allocuvm(old: u32, new: new: u32, limit: u32) -> Option<(u32, u32)>`  
- **Return semantics**:  
  - `None` iff `new >= limit`.  
  - `Some((old, old))` iff `new < old` (shrinking → no-op).  
  - `Some((rounded_old, new))` iff `old ≤ new < limit`, where  
    `rounded_old = (old.wrapping_add(0xFFF)) & !0xFFF`  
    (i.e., round *up* to next 4KB boundary; `0xFFF = 4095`).  
  - `rounded_old` is *inclusive* start, `new` is *exclusive* end (i.e., `[rounded_old, new)`).  
- **Guarantees preserved from C**:  
  - `rounded_old ≥ old` (trivially true via rounding).  
  - `rounded_old ≤ new` (since `old ≤ new` and rounding only increases `old`).  
  - No allocation is performed in this function—this is a *contract* function only (C does the actual page allocation in the caller).  
  - No side effects; pure arithmetic.

---

**2. Control-Flow Steps**

| Step | Condition / Action | Rust Equivalent | Notes |
|------|--------------------|-----------------|-------|
| 1 | `if (new >= limit)` → return `NULL` (i.e., `None`) | `if new >= limit { return None; }` | Reject invalid request; `limit` is exclusive upper bound. |
| 2 | `else if (new < old)` → return `(old, old)` | `if new < old { return Some((old, old)); }` | Shrinking → no change in mapping; empty range `[old, old)`. |
| 3 | Else (`old ≤ new < limit`) → compute rounded start | `let rounded_old = old.wrapping_add(0xFFF) & !0xFFF;`<br>`Some((rounded_old, new))` | `wrapping_add` avoids panic on overflow (C uses `+` without overflow check; Rust must match). |
| 4 | *No failure case* (unlike C, where actual page alloc may fail) | *Not modeled here* | C layer above (`allocuvm` in kernel) calls this *and* does page allocation + rollback. This function is the *contract logic only*. |

---

**3. Integer & Bounds Rules**

| Aspect | Specification |
|--------|---------------|
| **Types** | All `u32` (32-bit unsigned). `limit`, `old`, `new`, result tuples all `u32`. |
| **Width** | Fixed 32-bit. |
| **Overflow** | `wrapping_add` used to match C’s unsigned integer wrap (no UB). |
| **Alignment** | `rounded_old` is always `0x1000`-aligned (4KB). |
| **Range checks** | `new < limit` enforced; no check on `old` vs `limit` (e.g., `old` may be ≥ `limit` in C *only* if previously valid, but caller ensures monotonicity). |

---

**4. Ownership & Safety**

- **No heap allocation**, no `Box`, no `Vec`, no runtime allocation.  
- **Pure function**: `unsafe` only if `wrapping_add`/bitwise ops were unsafe—but they are `const fn`, and all operations are safe.  
- **No mutable state**: function is `const fn` *compatible* (but not marked `const` unless needed; keep simple).  
- **No FFI**: pure Rust math. C compatibility ensured by binary representation and semantics.

---

**5. Edge Cases to Verify in Tests**

| Input | Expected | Rationale |
|-------|----------|-----------|
| `(0, 0, 0x1000)` | `Some((0, 0))` | `new < old`? No → `new == old` → fall to step 3. `rounded_old = (0 + 4095) & !4095 = 4095 & 0xFFFFF000 = 0`. So `Some((0, 0))`. |
| `(1, 0, 0x1000)` | `Some((1, 1))` | `new < old` → shrinking → return `(old, old)`. |
| `(4096, 4096, 0x1000)` | `Some((4096, 4096))` | `rounded_old = (4096+4095) & !4095 = 8191 & 0xFFFFF000 = 8192?` → **No!** 4096 is 0x1000, so `4096 + 4095 = 8191`. `8191 & 0xFFFFF000 = 8192?` → `0xFFFFF000` is `4294963200`. `8191 & 0xFFFFF000 = 8192?` → **No**, `8191 & 0xFFFFF000 = 0x1FFF & 0xFFFFF000 = 0x1000 = 4096`. |
| `(4097, 4096, 0x80000000)` | `Some((4097, 4097))` | `new < old` → shrink → return `(old, old)`. |
| `(4097, 8193, 0x80000000)` | `Some((8192, 8193))` | Step 3: `(4097 + 4095) = 8192`, `8192 & !4095 = 8192`. |
| `(0xFFFFFFFF, 0, 0x1000)` | `Some((0xFFFFFFFF, 0xFFFFFFFF))` | `new < old` (shrinking), so return `(old, old)`. |

> ✅ All examples align: `(4097, 8193, ...)` → `(8192, 8193)`, `(4097, 4096, ...)` → `(4097, 4097)`.

---

**6. Responsibilities**

| Component | Responsibility |
|-----------|----------------|
| **`allocuvm` function (this one)** | Pure contract logic: input validation, arithmetic, return range. |
| **Kernel caller** | Allocates *actual pages* between `[rounded_old, new)`; handles OOM, page faults, TLB invalidation. If allocation fails, it must *not* call this function again (idempotent), and rollback if partial. |
| **Rust adapter** | Must ensure `u32` input is valid user address range (e.g., `< USER_LIMIT`). This function *assumes* caller enforces `limit ≤ USER_LIMIT`. |

---

**Typed Skeleton (Do Not Implement)**

```rust
pub fn allocuvm(old: u32, new: u32, limit: u32) -> Option<(u32, u32)> {
    // TODO: implement control flow per brief
    unimplemented!()
}
```

✅ Ready for second pass: implement body following exact steps above.
