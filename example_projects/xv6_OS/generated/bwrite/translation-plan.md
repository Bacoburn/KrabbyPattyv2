**Translation Brief for `bwrite` (C → Rust)**  
*Target: xv6 x86 kernel port — minimal, unsafe-aware, contract-preserving*

---

### **1. Control-flow steps (must be preserved exactly)**  
1. **Lock check**: If `locked == false`, skip all further work and return `Err(())` *without* calling `submit`.  
2. **Dirty flag set**: If `locked == true`, unconditionally compute `flags | 0x4` (i.e., set `B_DIRTY` bit), *overwriting any prior B_DIRTY state*.  
3. **Submit call**: Invoke `submit(flags_dirty)` exactly once, passing the new flags.  
4. **Result**: After successful `submit`, return `Ok(())`.  

> **Note**: The `panic("bwrite")` in C occurs *only* when the sleep lock isn’t held. The Rust adapter must map `Err(())` → panic in the caller, matching C’s `panic()` semantics.

---

### **2. Types & integer widths**  
- `locked`: `bool` (Rust `bool`, C `int` → 0/1 trusted)  
- `flags`: `i32` (C `int`, 32-bit signed; only lower 12 bits used for flags, but *preserve full width*)  
- `submit`: `impl FnOnce(i32)` — captured once, called exactly once if `locked == true`  
- `B_DIRTY`: constant `0x4` (32-bit mask)  
- Return type: `Result<(), ()>` (unit `Err` used as sentinel, *not* `Error` trait)

---

### **3. Bounds & ownership rules**  
- `flags` is borrowed immutably; no mutation of caller’s value.  
- `submit` is consumed (by value) and called at most once.  
- `locked` is a *caller-provided guarantee* that the sleep lock is held — Rust must trust `locked == true` implies lock integrity.  
- **No heap allocation**, no panics inside `bwrite`.  
- **No side effects** unless `locked == true` *and* `submit` is called.

---

### **4. Edge cases to handle**  
| Case | Expected Behavior | Rationale |  
|------|-------------------|-----------|  
| `locked == false` | Return `Err(())`, do **not** call `submit` | Mirrors C `panic()` on lock violation |  
| `locked == true`, `flags == 0x0` | Call `submit(0x4)` | Sets B_DIRTY (0x4) |  
| `locked == true`, `flags == 0x4` | Call `submit(0x4)` *again* (idempotent, per C: `|= B_DIRTY`) | C does `flags |= B_DIRTY` even if already set |  
| `locked == true`, `flags == 0x2` | Call `submit(0x6)` | `0x2 | 0x4 = 0x6` (e.g., B_VALID ∪ B_DIRTY) |  
| `locked == true`, `flags == -1` (all bits set) | Call `submit(-1)` | `i32::MAX | 0x4 == -1` (due to sign extension) — preserve full bit pattern |  

> ⚠️ **Critical**: Do *not* use saturating/arithmetic ops — use raw bitwise OR.

---

### **5. Adapter responsibilities (outside function body)**  
- The **kernel adapter** must guarantee:  
  - `locked` = `true` iff `holdingsleep(&b->lock)` returned non-zero in C.  
  - `flags` = `b->flags & 0xFFF` (or full `b->flags`, depending on C ABI; prefer full `i32` to preserve all bits).  
  - On `Err(())`, adapter panics with `"bwrite"` (mirroring C).  
- The **generated function** (this spec) must *only* encode the logic above — no memory access, no locking, no panic.

---

### **6. Typed skeleton (body to be filled in second pass)**  
```rust
pub fn bwrite(
    locked: bool,
    flags: i32,
    submit: impl FnOnce(i32),
) -> Result<(), ()> {
    // TODO: Implement control flow and bit logic per spec
    unimplemented!()
}
```

✅ **Ready for implementation** — no preambles, no side effects.
