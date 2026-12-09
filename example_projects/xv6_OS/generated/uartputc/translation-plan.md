**Translation Brief: `uartputc`**  
*Target: Small, safe, no-std Rust translation of xv6’s `uartputc` behavior*

---

### 1. **Function Signature (pub, no-std compatible)**  
```rust
pub fn uartputc(
    present: bool,                // true if UART hardware is present
    byte: i32,                    // byte to write (0–255; higher bits ignored)
    mut status: impl FnMut() -> u8, // polls UART status register (bit 5 = TX ready)
    mut delay: impl FnMut(),      // delay (e.g., busy-wait loop)
    write: impl FnOnce(i32),      // writes byte to UART data register (once)
)
```
- **Integer types**: `byte: i32`, `status()` returns `u8`, `write` receives `i32`.  
- **Ownership**: All closures are consumed/mutably borrowed *only during execution*. `write` is `FnOnce` (used exactly once, if at all).  
- **No dynamic allocation**. Uses no panics or `Result`.  
- **No undefined behavior**: all operations are safe; `delay` is called unconditionally per spec.

---

### 2. **C Behavior to Preserve (xv6 `uartputc` semantics)**  
From `uart.c` (xv6):  
```c
void uartputc(int c) {
  if (!uart_available()) return;          // present == false → early exit
  int i;
  for (i = 0; i < 128; i++) {           // poll up to 128 times
    if (inb(UART_LSR) & 0x20) break;   // bit 5 (0x20) = TX ready
    delay();
  }
  outb(UART_DATA, c);                    // write once, regardless of readiness
}
```
- **Critical constraint**: `delay()` is called *every* loop iteration *including* the last one *if polling fails*, but *not* if polling succeeds early.  
  *(Clarification from xv6: `delay()` is outside `if (bit set) break;` → called on every iteration.)*  
- **Write always happens**: Even if TX ready bit never set (i.e., UART not ready), `write` is called once.  
- **No data masking**: `write` receives raw `i32`, but caller (xv6) passes `c` as `int` (0–255 expected).  
- **Timeout**: 128 iterations max.  
- **No error reporting**: Silent failure if UART unready.

---

### 3. **Rust Control-Flow Steps**  
1. **Early exit**: If `present == false`, return *immediately* (no closures called).  
2. **Poll loop (up to 128×)**:  
   a. Loop counter `i` in `0..128` (usize).  
   b. Call `status()` → `u8`.  
   c. Check if bit 5 (0x20) is set: `if status & 0x20 != 0 { break; }`.  
   d. **Call `delay()` unconditionally** *after* checking, *even if this is the last iteration*.  
   e. Continue loop.  
3. **Write step (after loop)**:  
   a. Call `write(byte)` *exactly once*, regardless of loop outcome.  
   b. `write` is `FnOnce`, so must be called *after* all mutability ends.  

---

### 4. **Bounds & Safety Rules**  
- `byte`: Valid as `i32`, but caller must ensure 0–255 (kernel convention).  
- `status`: Only bit 5 used; other bits ignored.  
- `delay`: Called *128× maximum*, *at least 0×*, but *at most 128 times*.  
- `write`: Called *at most once* (if `present == true`).  
- **No mutable aliasing**: Closures do not escape function scope.  
- **No panics**: All operations infallible (per xv6 contract).  
- **Ownership**: `write` is moved and invoked exactly once *after* loop; `status`/`delay` used mutably.

---

### 5. **Edge Cases to Check**  
| Case | Behavior |  
|------|----------|  
| `present == false` | Return *before* any closure call. |  
| `status()` returns `0x20` on 1st poll | Loop runs once: `delay()` called *after* success (per xv6 `for (i=0; i<128; i++) { ... } delay();`). |  
| `status()` *never* returns `0x20` | Loop completes 128×, `delay()` called 128×, then `write(byte)` runs. |  
| `byte` has high bits set (e.g., `0xFF00`) | Passed as-is to `write`; *xv6 writes raw byte, but upper bits are ignored by hardware.* Rust does *not* mask (matching C). |  
| Closures panic | Undefined in `no_std`; assume closures never panic (kernel discipline). |  

---

### 6. **Responsibility Split**  
| Component | Responsibility |  
|-----------|----------------|  
| **`present`** | Logical flag; if `false`, entire UART write skipped. |  
| **`status`** | Reads hardware status register; returns `u8`. |  
| **`delay`** | Inserts fixed/adaptive delay (e.g., `rdtsc` loop). |  
| **`write`** | Writes `i32` to UART data register (xv6: `outb(UART_DATA, byte as u8)`). |  
| **`uartputc`** | Orchestrates polling, delay, and write *in strict order* per spec. |  

---

### 7. **Typed Skeleton (Body for Second Pass)**  
```rust
pub fn uartputc(
    present: bool,
    byte: i32,
    mut status: impl FnMut() -> u8,
    mut delay: impl FnMut(),
    write: impl FnOnce(i32),
) {
    // TODO: Implement per spec above.
    // Use `for _ in 0..128 { ... }` loop with explicit `delay()` call *after* status check.
    // Ensure `write(byte)` is called exactly once if `present`.
}
```  
**Note**: Do not mask `byte` before passing to `write`. Preserve all xv6 timing semantics (poll 128× max, delay unconditionally).
