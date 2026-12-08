**Translation Brief #1: `bread` (xv6 buffer read)**

---

**1. Purpose & Contract**

The Rust function `bread` models the *xv6 kernel’s `bread` function*, adapted to a safe abstraction for a C-to-Rust translation layer. It is **not** the direct implementation of xv6 `bread`, but a *kernel adapter* that interfaces with an existing C-managed buffer and I/O subsystem. Its responsibility is to conditionally trigger a disk transfer *only if needed*, respecting the provided flags.

- **Input**: `flags: i32`, `transfer: impl FnOnce()`  
- **Behavior**:  
  - If bit `B_VALID = 0x2` is **not set** in `flags`, invoke `transfer` **exactly once**.  
  - If `B_VALID` **is set**, skip `transfer` entirely — even if other flags (e.g., error, dirty) are present.  
- **Postcondition**: `transfer` is called **at most once**; never repeated.  
- **Ownership & Safety**:  
  - The buffer, device, block number, and disk I/O state are managed externally (C side).  
  - This function **must not** mutate `flags`, the buffer, or any C state.  
  - The `transfer` closure may contain unsafe FFI code; the Rust side only *decides* whether to invoke it.

> ✅ **Key**: This is a *control-flow adapter* — not the full `bread` logic (which includes `bget`, `iderw`, etc.). Those remain in C.

---

**2. Control-Flow Steps (in Rust)**

1. **Extract `B_VALID` bit**  
   - Compute `B_VALID = 0x2`.  
   - Check `(flags & B_VALID) == 0`.

2. **Conditional invocation**  
   - If above is `true`: call `transfer()`.  
   - Else: return.

3. **Return**  
   - Return unit: `()` (C returns `struct buf*`, but this adapter assumes the C caller *already has the `buf*` and `struct buf*` returned separately; this function only handles *transfer scheduling*).

---

**3. Rust Signature & Typing**

```rust
pub fn bread(flags: i32, transfer: impl FnOnce()) {
    // skeleton body (to be filled in second pass)
}
```

- **`flags: i32`**  
  - Width: 32-bit signed integer (matches `uint` in xv6 x86, which is `unsigned int` → 32-bit on i386).  
  - Interpretation: bitfield of buffer flags (only `B_VALID=0x2` is used here).  

- **`transfer: impl FnOnce()`**  
  - Trait bound ensures the closure is consumed exactly once (no double-calls, no reuse).  
  - Allows capturing state, but Rust guarantees single invocation *if* called once.  

- **Return type**: `()`  
  - C returns `struct buf*`, but that is out-of-scope here — handled by a *separate* adapter (e.g., `bget` wrapper).  
  - This function only controls *whether to trigger I/O*, not buffer allocation.

---

**4. Bounds & Ownership Rules**

| Aspect | Rule |
|-------|------|
| **`flags`** | Read-only. Must not be mutated. Checked bits are fixed (`0x2`). No overflow or out-of-range — `i32` covers all xv6 flag combinations. |
| **`transfer`** | Borrowed (moved) into the function. Must be called **at most once**. Cannot be cloned or reused. |
| **Side effects** | None in Rust side. I/O, memory, locks managed by C (C caller holds `sleeplock`, buffer, etc.). |
| **Safety** | `transfer` may call unsafe C (`iderw`, IDE driver). This function *does not* provide safety guarantees beyond call-count. |

---

**5. Edge Cases & Checks Required**

| Case | Action | Reason |
|------|--------|--------|
| `flags == 0x0` (no bits set) | Call `transfer` once | `B_VALID` not set → need I/O |
| `flags == 0x2` (`B_VALID` only) | Skip `transfer` | Buffer already valid |
| `flags == 0x3` (`B_VALID | another bit`) | Skip `transfer` | `B_VALID` is set — overrides all else |
| `flags == 0xFFFFFFFF` (all bits set) | Skip `transfer` | Only `B_VALID` matters |
| `transfer` panics | Undefined behavior (like C crash) | Not recoverable; Rust will unwind — but kernel typically avoids panics. |
| `transfer` is zero-sized type closure | Still fine — `FnOnce` supports it | No runtime cost; only compile-time check. |

---

**6. C Behavior to Preserve**

- `bread` in xv6 *calls `iderw(b)` only if `(b->flags & B_VALID) == 0`*.  
- In our Rust adapter:  
  - `b->flags & B_VALID` is abstracted as `flags & B_VALID`.  
  - `iderw(b)` is abstracted as `transfer()`.  
- **Do not duplicate**: No buffer lookup, no lock management, no `struct buf*` — those belong in other adapters.  
- **Do not interpret other flags**: Only `B_VALID` is examined.

---

**7. Responsibilities Split**

| Component | Responsibility |
|-----------|----------------|
| **`bread` adapter** (this Rust function) | - Decide whether to invoke `transfer` based on `B_VALID` flag.<br>- Guarantee exactly-once or zero calls. |
| **Caller (C side)** | - Provide valid `flags` (buffer state from `bget`).<br>- Acquire/release `sleeplock` on buffer.<br>- Implement `transfer` (e.g., `iderw(b)` wrapper).<br>- Return the `struct buf*` to the original caller. |
| **Driver (C side)** | - Perform actual disk I/O *inside* `transfer`. |

---

**8. Typed Skeleton (to be filled)**

```rust
// TODO: Implement control-flow logic per brief
pub fn bread(flags: i32, transfer: impl FnOnce()) {
    const B_VALID: i32 = 0x2;
    // ...
}
```

> ✅ Ready for second-pass implementation.  
> Next step: insert `if` check and call site, no other logic.
