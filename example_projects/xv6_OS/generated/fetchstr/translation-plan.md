**Translation Brief #1: `fetchstr` Function (C-to-Rust)**

---

**1. Overall Contract & Purpose**  
Implement a kernel-adjacent helper that safely reads a NUL-terminated string from a *user-provided virtual address range* ( `[start, limit)` ), without trusting the input. The function returns the byte count (length) of the string *excluding* the NUL terminator, or `-1` on error.

---

**2. Parameter Semantics (Match C Behavior Exactly)**  

| Parameter | Type | C Equivalent | Semantics |
|-----------|------|--------------|-----------|
| `start`   | `u32` | `uint start` | Starting virtual address (inclusive). Must be `< limit`. |
| `limit`   | `u32` | `uint limit` | Upper bound (exclusive). Defines maximum address to read *up to*. |
| `publish` | `impl FnOnce()` | `void (*publish)(char *)` | Callback invoked *once* before any byte read. In C: sets the output pointer (e.g., `*buf = (char*)start`). In Rust: side-effect-only (e.g., sets up a buffer pointer). |
| `read`    | `impl FnMut(u32) -> u8` | `uchar (*read)(uint addr)` | Callback to read a byte at absolute virtual address `addr`. Must only be called for `start <= addr < limit`. |

> ✅ **Important**: `publish` is *always* called if `start < limit`, regardless of whether the string is found or `read` is invoked. `read` is called at most `limit - start` times (one per byte), but may be called *fewer* if a NUL is found or `start >= limit`.

---

**3. Control-Flow Steps (Exact Order)**  

1. **Bounds check**:  
   - If `start >= limit`, immediately return `-1`.  
   - *No callbacks invoked.*

2. **Publish phase**:  
   - Call `publish()` **exactly once**, *before* any byte is read or any length is determined.  
   - (Rust note: `FnOnce` ensures it’s called at most once and can consume captured state.)

3. **Scan phase** (if `start < limit`):  
   - For each address `addr` in `[start, limit - 1]` (ascending, 1-byte increments):  
     a. Call `read(addr)` to obtain `byte: u8`.  
     b. If `byte == 0` (NUL terminator):  
        - Return `count`, where `count = addr - start`.  
        - *(i.e., number of bytes *before* the NUL)*  
     c. Otherwise, continue.  
   - If loop completes without finding NUL:  
     - Return `-1`.

---

**4. Integer Types & Widths (Platform-agnostic, 32-bit addr space)**  

| Symbol | Rust Type | Width | C Source Equivalent |
|--------|-----------|-------|---------------------|
| `start` | `u32` | 32-bit | `uint` (assumed `unsigned int`, 32-bit) |
| `limit` | `u32` | 32-bit | `uint` |
| `addr` (loop) | `u32` | 32-bit | Used as `uint` internally |
| `count` / return | `i32` | 32-bit signed | `int` (e.g., `int ret` in C) |
| `byte` | `u8` | 8-bit | `uchar` (`unsigned char`) |

> ✅ Rust `u32` and `i32` match typical `uint`/`int` on 32-bit x86. Use `u32` for addresses throughout.

---

**5. Safety, Bounds & Ownership Rules**  

- **No unsafe Rust needed inside `fetchstr`** (assuming `read` and `publish` are safe abstractions).  
- `read` is *only* called for `addr ∈ [start, limit-1]`. The caller (`read` implementor) must guarantee validity of those reads—but `fetchstr` must never read *outside* `[start, limit)`.  
- `publish()` must be called *at least once* when `start < limit`, even if `start == limit-1` and no bytes are valid.  
- `read()` may be called *zero times* (e.g., if `publish()` itself causes early termination — but per spec, it’s not used that way; we follow strict C semantics: `publish` is side-effect-only for pointer setup, then scanning begins).  
- Return values:  
  - `-1` = error (invalid range, or no NUL found in range)  
  - `>= 0` = string length (number of bytes before NUL)  
  - *Guaranteed*: `count <= limit - start - 1` (if found), or `-1` (if not).

---

**6. Edge Cases to Handle (checked explicitly)**  

| Case | Expected Behavior | Why |
|------|-------------------|-----|
| `start == limit` | Return `-1` | Empty range; no addresses to scan. |
| `start + 1 == limit` | Call `publish()`, then call `read(start)` once. If `0`, return `0`; else `-1`. | Exactly one byte to check. |
| `start == 0xFFFFFFFF`, `limit == 0x100000000` (overflow wrap) | In Rust `u32`, `start >= limit` (since `limit` would be `0x00000000` mod 2³²), so returns `-1`. | Guarded by `start >= limit` check — avoid wrap. |
| NUL byte at `start` | Return `0`. | String of length 0 is valid. |
| NUL at `limit - 1` | Return `limit - start - 1`. | Includes up to `limit-2`, terminator at `limit-1`. |
| No NUL found (all non-zero bytes) | After scanning `limit-1`, return `-1`. | Per contract. |
| `read(addr)` returns 0 in last byte (`limit-1`) | Return `limit - start - 1` — valid string. | Correct. |
| `read(addr)` returns 0 *after* `limit-1`? | *Impossible* — `read` must only be called in `[start, limit-1]`. `fetchstr` enforces bounds. | `fetchstr` is responsible for not over-reading. |

---

**7. Partitioning of Responsibilities**  

| Responsibility | Belongs to `fetchstr` (generated function) | Belongs to `read`/`publish` (adapter) |
|----------------|---------------------------------------------|----------------------------------------|
| Validate `start < limit` before calling `publish` | ✅ Yes | — |
| Call `publish()` exactly once per successful entry | ✅ Yes | — |
| Only call `read` for `addr ∈ [start, limit)` | ✅ Yes | — |
| Interpret `read(addr) == 0` as terminator | ✅ Yes | — |
| Compute and return correct `count` (distance from `start`) | ✅ Yes | — |
| Handle address-space boundaries (e.g., `limit` overflow) | ✅ Yes (via `u32` semantics) | ❌ — |
| Perform actual memory read (physical or virtual) | — | ✅ Yes |
| Set output pointer (e.g., to `start`) in kernel context | — | ✅ Yes (via `publish`) |

---

**8. Typed Skeleton (Rust)**  

```rust
pub fn fetchstr(
    start: u32,
    limit: u32,
    publish: impl FnOnce(),
    mut read: impl FnMut(u32) -> u8,
) -> i32 {
    // TODO: bounds check and early exit
    // TODO: invoke publish()
    // TODO: scan [start, limit) for NUL, track count
    // TODO: return count or -1
}
```

> ✅ Body omitted for second pass. Use exactly this signature, types, and contract.

--- 

End of Translation Brief #1. Ready for implementation.
