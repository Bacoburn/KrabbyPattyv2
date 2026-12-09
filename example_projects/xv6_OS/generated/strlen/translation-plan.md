**Translation Brief #1: `strlen` for xv6-style kernel (C-to-Rust)**

**1. Purpose & Contract**  
Translate the C standard library function `strlen(const char *s)` into a Rust function with a *callback-based* string abstraction. This supports reading from arbitrary memory (e.g., MMIO, protected regions, or user-space buffers) via a safe interface. The function must **not** assume null-termination safety; it must stop exactly at the first `0` byte and **never read past it**.

---

**2. Core Behavior to Preserve (from C `strlen`)**  
- Starts at index `0`.  
- Advances linearly (index `i ← i+1`).  
- Calls a read function at each index.  
- Returns the index of the *first* zero byte (i.e., length of non-zero prefix).  
- Reads **exactly** `len + 1` bytes (including the terminator).  
- Reads **no further** after encountering `0`.  
- Treats all bytes equally: `0x80`–`0xFF` are non-zero; only `0x00` terminates.  
- Returns `usize` (matching `size_t` on target: 32-bit or 64-bit as per kernel config — assume **64-bit** for modern x86, but keep `usize` to match platform).  

---

**3. Required Rust Signature**  
```rust
pub fn strlen(read: impl FnMut(usize) -> u8) -> usize
```

- `read`: A mutable closure (or function pointer) that takes a `usize` *byte offset* (≥0) and returns a `u8` value at that address.  
- **No `unsafe` required in signature** (reader must be trusted to handle bounds), but internal safety relies on the caller.  
- Returns `usize` — the index (offset) of the terminating `0`, i.e., the string length.

---

**4. Control-Flow Steps (Algorithm)**  
1. Initialize `i = 0`.  
2. Loop:  
   a. Call `read(i)`.  
   b. If result is `0`, break.  
   c. Else, increment `i`.  
3. Return `i`.  

*Note*: The loop must be a simple `while`/`loop` — no vectorization or short-circuit optimizations that would alter read count.

---

**5. Bounds, Safety & Edge Cases**  
- **Caller responsibility**: Ensure `read(i)` is defined for all `i` in `[0, len]`, where `len` is the true string length. The function itself **must not impose an arbitrary max limit** (xv6 kernels typically do *not* enforce one in `strlen`).  
- **No explicit bounds check inside `strlen`**: Because the callback is trusted; however, *if* the caller passes a malformed closure that panics or returns false on overflow, that’s a caller bug.  
- **Critical edge case**: Input is an *empty string* (`"\0"`).  
  → Expected behavior: `read(0)` returns `0`, function returns `0`.  
- **Critical edge case**: Input string has no null terminator (i.e., malformed memory).  
  → Behavior *undefined per C standard*, but in kernel context, **caller must ensure termination**. The Rust implementation must *not* add safety checks (e.g., no timeout/limit) — that’s a design choice left to the kernel adapter.  
- **High-bit bytes (`0x80..=0xFF`)**: Treated as non-zero — same as C.  

---

**6. Ownership & Closure Semantics**  
- `read` is `impl FnMut(usize) -> u8`:  
  - Mutable — may update internal state (e.g., current buffer pointer).  
  - Called exactly once per index *up to and including* the terminator.  
- No heap allocation or `Box` in signature — supports stack closures, function pointers, or `Arc<Mutex<...>>` wrappers.  
- No requirement to be `Send`/`Sync`; kernel may run single-threaded.

---

**7. Adapter Responsibilities**  
| Responsibility | Where handled |
|----------------|---------------|
| Provide correct `read` closure (e.g., mapping offsets to physical addresses) | Caller (kernel adapter) |
| Ensure `read` is never called beyond the terminator | Caller (adapter) |
| Handle memory protection faults (e.g., page fault on access) | Adapter (`read` must not panic or segfault — likely handled by trap handler *before* `read` is called) |
| Set upper bound / timeout for malformed strings | ❌ **Not** handled by `strlen`; per C spec, *not* this function’s job |

---

**8. Typed Skeleton (Body to be implemented in second pass)**  
```rust
/// Returns the length (number of non-zero bytes) of a NUL-terminated string
/// via an abstract read callback.
pub fn strlen(mut read: impl FnMut(usize) -> u8) -> usize {
    // TODO: Implement loop with incrementing index, reading until 0.
}
```

--- 

**Next Steps**: In the second request, generate the loop body, ensuring no early exit before the first zero, and no off-by-one errors.
