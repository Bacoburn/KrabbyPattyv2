**Translation Brief #1: `tvinit` (x86 trap-vector initialization)**  
*Target: Rust function, low-level kernel code, strict memory safety.*

---

### 1. **Function Signature (Rust)**  
```rust
pub fn tvinit(
    vectors: usize,
    syscall: usize,
    mut write: impl FnMut(usize, bool, u8),
)
```  
- `vectors`: number of trap vectors (array length); `usize` (32-bit on x86, 64-bit on x86_64; but width irrelevant to logic).  
- `syscall`: trap vector number for system calls; must be `usize`.  
- `write`: callback invoked per vector entry; signature `(idx: usize, user: bool, dpl: u8)`  
  - `idx`: index (0..vectors-1), strictly increasing  
  - `user`: `true` only for syscall gate (user-accessible), else `false` (kernel-only)  
  - `dpl`: Descriptor Privilege Level; `0` for kernel gates, `3` for syscall gate  

---

### 2. **Control-Flow Steps**  
1. **Validate inputs** (only for safety—not C behavior, but required for Rust correctness):  
   - No overflow: `syscall < vectors` check **must be performed before** writing syscall entry.  
   - *Note:* `vectors == 0` is allowed → skip all writes.  

2. **Loop over indices `i` in `0..vectors`**:  
   - For **every** `i`, call `write(i, false, 0)` — kernel interrupt gates.  
   - **Immediately after** the loop, *if* `syscall < vectors`, call `write(syscall, true, 3)` — overwrites the syscall gate.  

3. **No modification of `vectors`, `syscall`, or `write`**—`write` is a pure callback.  

---

### 3. **Integer Widths & Bounds**  
- `usize`: platform-native unsigned int (32-bit: max `0xFFFF_FFFF`; 64-bit: larger; irrelevant for logic, but `vectors` must fit in pointer-sized index range).  
- `dpl`: `u8` (0–3), `user`: `bool` (`false`/`true`).  
- All indices are checked in bounds: `0 <= i < vectors`, `syscall < vectors` → use `syscall < vectors` (not `<=`).  

---

### 4. **Ownership & Safety Rules**  
- `write` is **mutable borrow only**—consumed once, no reuse.  
- **No heap allocation**. No panics expected (use `if` checks, not `unwrap`).  
- **No aliasing**: `write` not called concurrently.  
- **No memory unsafe operations**: rely on `FnMut` to ensure only safe callbacks.  

---

### 5. **C Behavior Preserved**  
- Initial fill: `write(i, false, 0)` for all `i ∈ [0, vectors-1]`.  
- Overwrite syscall entry: `write(syscall, true, 3)` **only if** `syscall < vectors`.  
- Order is strictly ascending for initial loop, syscall gate **last**.  
- Empty table (`vectors == 0`): `write` invoked `0` times.  
- **Do not** touch original handlers or lock—`tvinit` *only* initializes gate table via `write`.  
- `syscall` may be out-of-range (e.g., `syscall >= vectors`) → then syscall gate is *not* set.  

---

### 6. **Edge Cases to Check**  
| Case | Behavior |  
|------|----------|  
| `vectors == 0` | `write` called zero times. |  
| `syscall == vectors` or `syscall > vectors` | No syscall gate written. |  
| `syscall == 0` | First gate (`i=0`) overwritten to syscall gate *after* loop. |  
| `vectors == 1` & `syscall == 0` | `write(0, false, 0)` then `write(0, true, 3)` (final state: syscall gate). |  
| `syscall == vectors - 1` | Last initial gate overwritten by syscall gate. |  

---

### 7. **Responsibility Split**  
| Component | Responsibility |  
|-----------|----------------|  
| **Generated `tvinit` function** | – Iterate indices in order<br>– Call `write` per spec<br>– Perform bounds check on `syscall` |  
| **Kernel adapter** (caller of `tvinit`) | – Provide `vectors`, `syscall`, `write`<br>– Manage actual trap gate memory (e.g., `TSS`, GDT, or per-CPU tables)<br>– Initialize tick lock *after* `tvinit` returns (per C spec) |  

---

### 8. **Typed Skeleton**  
```rust
pub fn tvinit(
    vectors: usize,
    syscall: usize,
    mut write: impl FnMut(usize, bool, u8),
) {
    // TODO: fill loop & syscall override
}
```

✅ Ready for second pass to implement body.
