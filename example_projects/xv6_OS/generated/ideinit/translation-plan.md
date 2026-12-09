**Translation Brief: `ideinit` (C → Rust)**  
*Target: xv6-style x86 kernel environment; no_std, no alloc, minimal unsafe; 32-bit x86.*

---

### 1. **Control-Flow Steps (Per C Behavior)**  
1. **Select disk 1**: Call `select(0xF0)` (argument `0xF0` as `u8`).  
2. **Poll status (≤1000 iterations)**:  
   - Loop up to 1000 times (`0..=999` or `1..=1000`), calling `status()` each iteration.  
   - On first non-zero result, **immediately break** and record `true`.  
   - On zero result, continue.  
3. **Cleanup/select disk 0**: After loop (regardless of outcome), call `select(0xE0)`.  
4. **Return**: `true` iff a non-zero status was observed *during polling*.

> ⚠️ **Critical**: Disk 0 must be re-selected *even if polling exhausts* — i.e., `select(0xE0)` is unconditional.

---

### 2. **Rust Signature & Contracts**  
```rust
pub fn ideinit(
    mut select: impl FnMut(u8),
    mut status: impl FnMut() -> u8,
) -> bool
```
- **Input lifetimes**: `'static` (no borrowing; closures capture by move if needed).  
- **Return type**: `bool`.  
- **Side effects only via closures** — no direct I/O in Rust function body.  
- **No panics allowed** (kernel context); panic = `loop {}` or `ud2` equivalent.  
- **Integer widths**:  
  - `u8` for all values: `0xF0`, `0xE0`, `0x00..=0xFF`.  
  - Counter: `u32` or `usize` (x86-safe, but `u16` suffices for ≤1000).  

---

### 3. **Ownership & Safety Rules**  
- **No unsafe code in `ideinit`** — closures *may* contain unsafe (handled elsewhere).  
- **Closures are trusted**:  
  - `select`: May perform I/O (e.g., `outb(port, val)`), must be idempotent if called repeatedly.  
  - `status`: Must return *current controller status* (e.g., `inb(port)`), side-effect free w.r.t. state.  
- **No mutation of inputs** (only `FnMut` to permit internal state, but caller controls mutation).  
- **Bounds check**: Poll ≤1000 times (counter ≤999 inclusive).  
- **Early exit**: Break on first `status() != 0`, no further polling.  

---

### 4. **Edge Cases & Checks**  
| Case | Expected Behavior |  
|------|-------------------|  
| `status()` returns `0x80` on first poll | Breaks, returns `true`, `select(0xE0)` called. |  
| All 1000 polls return `0x00` | Loop exhausts, `select(0xE0)` called, returns `false`. |  
| `select(0xF0)` fails (e.g., hangs, no-op) | Behavior undefined — but `ideinit` *still* must call `select(0xE0)` afterwards. |  
| `status()` returns non-`u8` bits (e.g., `0xFF` due to noise) | Treated as non-zero → early exit. |  
| Re-entrancy? | Not required; kernel is single-threaded (SMP not assumed). |  

---

### 5. **Responsibility Boundaries**  
| Part | Kernel adapter must handle | Generated `ideinit` handles |  
|------|----------------------------|-----------------------------|  
| I/O ports, timing, MMIO | Low-level I/O (e.g., `outb`, `inb`) | Pure control flow; no hardware details |  
| Interrupts | Already configured (per spec) | Not involved in `ideinit` |  
| Error recovery | None beyond control flow | Unconditionally call `select(0xE0)` |  
| Return value semantics | Interpreted as "disk 1 present" | Compute `true` iff non-zero status observed |  

---

### 6. **Typed Skeleton (Body Left for Second Pass)**  
```rust
pub fn ideinit(
    mut select: impl FnMut(u8),
    mut status: impl FnMut() -> u8,
) -> bool {
    // TODO: Implement per spec (see control-flow & edge cases above).
    // - Call select(0xF0) to select disk 1.
    // - Poll status up to 1000 times, break on non-zero.
    // - Call select(0xE0) unconditionally after polling.
    // - Return true iff non-zero status seen.
    unimplemented!()
}
```
