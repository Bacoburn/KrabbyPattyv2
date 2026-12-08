**Translation Brief: `idewait`**

**1. C Source & Contract (Reference)**  
From xv6 (` ide.c`):
```c
int idewait(int check_error)
{
  int n, status;

  // Wait for device to be not busy and ready
  for(n = 0; n < 1000; n++){
    status = inb(0x1f7);
    if((status & 0xc0) == 0x40)
      break;
  }
  if((status & 0xc0) != 0x40)
    panic("idewait: not ready");

  if(check_error && (status & 0x21))  // 0x20 = device fault, 0x01 = error
    return -1;

  return 0;
}
```

**2. Rust Translation Requirements**

**Signature**  
```rust
pub fn idewait(check_error: bool, mut read: impl FnMut() -> u8) -> i32
```

**Type & Width Rules**  
- `check_error`: `bool` (`u8` internally, but passed as Rust `bool`)
- `read`: closure returning `u8` (8-bit unsigned)
- Status register read: `u8`
- Loop counter `n`: **not needed in Rust**; xv6 has timeout loop but spec omits it. *Per instruction: do not emulate timeout* — only wait *until* condition met. However, for robustness in real use (if desired by adapter), *optional* backpressure (e.g., timeout) is the adapter’s responsibility, not the function’s.

**Control-Flow Steps (Exactly)**  
1. **Poll loop**: Repeatedly call `read()` → store result as `status: u8`.  
2. **Check readiness condition**: Test `(status & 0xC0) == 0x40`.  
   - `0xC0` = bits 7:6 (busy: bit 7, ready: bit 6)  
   - `0x40` = ready (bit 6 set), not busy (bit 7 clear).  
   - **Do not return early if condition not met** — keep polling.  
3. **On first sample where `(status & 0xC0) == 0x40`**:  
   - *Use that same `status` value* (do not re-read).  
4. **If `check_error` is `true`**:  
   - Check if `status & 0x21` is non-zero (bit 5 = device fault (0x20), bit 0 = error (0x01)).  
   - If yes → return `-1` (`i32`).  
5. **Otherwise**: return `0` (`i32`).  

**Edge Cases & Conditions to Handle**  
- ✅ **Never early-return on non-ready samples** — only proceed when ready.  
- ✅ Use *same status value* for both readiness check and error check (i.e., no double-read after readiness).  
- ✅ `check_error = false` → ignore error bits.  
- ✅ Error bits checked *only after* readiness confirmed.  
- ❗ **Do not panic or abort** — C code panics on timeout; but per instruction, *no timeout is required*. The `impl FnMut` may block indefinitely; this function must not assume a timeout unless provided by the caller (e.g., via a custom `read` that times out).  
- ⚠️ `read()` may be side-effectful (I/O read); must be called *exactly once per loop iteration*.  
- ✅ No bounds issues — `u8` arithmetic is safe, bitwise ops wrap as expected.

**Ownership & Safety Rules**  
- `read` is a mutable reference to the closure; Rust enforces `FnMut`.  
- No heap allocation; pure functional behavior.  
- All arithmetic on `u8` is well-defined (bitwise and equality).  
- Return `i32` (not `isize`) to match C ABI.

**Responsibility Split**  
| Responsibility | Handled by: |  
|----------------|-------------|  
| Providing raw I/O access (e.g., reading port 0x1F7) | **Adapter/Kernelspace driver** (via `read` closure) |  
| Timeout (loop bound) | **Adapter** (if desired; *not* part of function spec) |  
| Polling loop & readiness check | **Generated `idewait` function** |  
| Error checking (when `check_error`) | **Generated `idewait` function** |  
| Converting `u8` → `i32` for return | **Generated `idewait` function** |  
| Handling side effects in `read` | **User of `idewait`** (via closure semantics) |

---

**Typed Skeleton (Body for Second Pass)**  
```rust
pub fn idewait(check_error: bool, mut read: impl FnMut() -> u8) -> i32 {
    // TODO: Poll until (status & 0xC0) == 0x40 using `read()`.
    // TODO: On success, optionally check error bits if `check_error`.
    // TODO: Return i32: 0 on success, -1 on error (if applicable).
    unimplemented!()
}
```
