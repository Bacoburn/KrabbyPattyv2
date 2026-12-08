**Translation Brief #1: `sys_uptime` (C-to-Rust)**  
*Target: xv6 x86 kernel syscall implementation*  

---

### **1. C Source Reference (for context)**  
```c
// kernel/sysproc.c
int sys_uptime(void) {
  acquire(&tickslock);     // locks kernel-wide tick counter
  int x = ticks;           // uint: unsigned 32-bit monotonic counter
  release(&tickslock);     // unlocks
  return x;
}
```
- `tickslock` is a `struct spinlock` (x86 atomic lock, non-reentrant).
- `ticks` is a `uint` (typedef for `unsigned int`), guaranteed ≤ 2³²−1.
- Behavior: acquire → read once → release → return as `int` (32-bit signed).

---

### **2. Contract & Behavioral Requirements**

| Aspect | Requirement |
|--------|-------------|
| **Function Signature** | `pub fn sys_uptime(lock: impl FnOnce(), ticks: impl FnOnce() -> u32, unlock: impl FnOnce()) -> i32` |
| **Execution Order** | 1. Call `lock()`, <br>2. Call `ticks()` *once* (and only once), <br>3. Call `unlock()`, <br>4. Return the `ticks()` result cast to `i32`. |
| **Return Semantics** | Return value is the *original 32-bit value* from `ticks()` reinterpreted as signed 32-bit (`i32`). Must preserve all 32 bits (i.e., `u32::MAX` → `-1`, `0x8000_0000` → `-2147483648`). |
| **Safety & Correctness** | - No UB: all arguments must be called exactly once, in order.<br>- `ticks()` is called *exactly once*, even on panic (handled by caller, but implementation must not double-call).<br>- `lock()`/`unlock()` represent the critical section’s boundaries. |
| **Edge Cases** | - `ticks() == 0` → return `0`<br>- `ticks() == u32::MAX` (4294967295) → return `-1` (i32 wraparound)<br>- `ticks() == 0x8000_0000` (2147483648) → return `-2147483648` (first negative value) |
| **Ownership/Borrowing** | - No data is owned or borrowed; functions are *single-use* (`FnOnce`), ensuring no capture misuse.<br>- No heap allocations, no `Box`, no `Rc`. Pure function composition. |

---

### **3. Implementation Responsibilities**

| Part | Responsibility |
|------|----------------|
| **`lock`** | Precondition: must be a no-panic or panic-unwinding-safe spinlock acquire (caller’s domain). |
| **`ticks`** | Must be idempotent in effect (i.e., no side-effects), but may be non-`Copy`. In xv6, `ticks` is a plain global, so the closure reads a `&'static u32`. |
| **`unlock`** | Must be called *after* reading ticks, regardless of `ticks()` result. |
| **`sys_uptime` body** | **Must not** reify `ticks()` beyond one call. Must cast *without* overflow/panic (use `as i32`, not `try_into()`). |

---

### **4. Typed Skeleton (Body to be filled)**

```rust
pub fn sys_uptime(
    lock: impl FnOnce(),
    ticks: impl FnOnce() -> u32,
    unlock: impl FnOnce(),
) -> i32 {
    // TODO: implement per contract
}
```

**Body specification (to be written in second pass):**  
1. Call `lock()`.  
2. Capture result of `ticks()` into a local (e.g., `let t = ticks();`).  
3. Call `unlock()`.  
4. Return `t as i32`.  

> ✅ **Note**: The cast `as i32` is *bitwise reinterpretation* of the 32-bit value, satisfying the requirement to preserve all bits. Rust’s `as i32` from `u32` is defined as wrapping modulo 2³² for signed conversion (per `std::mem::transmute` semantics for primitive casts).

--- 

Ready for second request with implementation.
