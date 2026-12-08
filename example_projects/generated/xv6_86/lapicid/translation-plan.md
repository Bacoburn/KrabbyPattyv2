**Translation Brief #1: `lapicid` Function**

**1. Target Signature (Rust)**  
`pub fn lapicid(present: bool, read_id: impl FnOnce() -> u32) -> i32`

**2. C Source Contract (Reference)**  
From `xv6` (e.g., `lapic.c`):  
```c
int lapicid(void) {
  if (!lapic_present)
    return 0;
  return lapic->id >> 24;  // high 8 bits of ID register
}
```  
Assume `lapic->id` is a 32-bit register read (e.g., via `*(volatile uint*)0xFEE00000`).  
- `lapic_present` is a compile-time or runtime flag indicating APIC presence.  
- On presence: reads the APIC ID register *once*, extracts bits [31:24], returns as signed int.

**3. Control-Flow Steps**  
1. Check `present`:  
   - If `false`, immediately return `0i32` (no side effects, no call to `read_id`).  
2. If `present == true`:  
   - Call `read_id()` exactly once.  
   - Extract bits [31:24] of the `u32` result (i.e., `read_id_val >> 24`).  
   - Cast the resulting `u8` to `i32` (zero-extended, safe, since top 8 bits ≤ `0xFF`).  

**4. Integer Specifications**  
| Entity | Type | Width | Constraints |  
|--------|------|-------|-------------|  
| `present` | `bool` | 1 bit (Rust) | Maps to C `bool`/`_Bool` (nonzero → `true`) |  
| `read_id` return | `u32` | 32 bits | Must be *nonnegative* (C `uint32_t`) |  
| Extracted value | `u8` → `i32` | 8 bits → 32 bits | Bitwise: `(x >> 24) as i32` |  
| Return value | `i32` | 32 bits | Range `[-2^31, 2^31-1]`; always `≥0` here (since `>>24` on `u32` yields `0..255`) |  

**5. Bounds & Safety**  
- `read_id()` may be called at most once — enforced by `FnOnce` trait.  
- No panics expected: shifting `u32` by 24 is always defined (1 ≤ shift ≤ width−1).  
- Extraction is well-defined: `u32 >> 24` yields `0..255` (fits `i32` without overflow).  
- No null pointers or undefined behavior: all operations are pure arithmetic.  

**6. Ownership & Lifetime Rules**  
- `read_id` is consumed once (by `FnOnce`), ensuring no double-read.  
- No heap allocation or mutable state in `lapicid` — it is `no_std`-compliant.  
- `lapicid` must not hold or expose `read_id` beyond its call.  

**7. Edge Cases to Handle**  
| Case | Behavior |  
|------|----------|  
| `present == false` | Return `0` *without* invoking `read_id`. |  
| `read_id()` returns `0xFFFF_FFFF` | Returns `255` (since `0xFFFF_FFFF >> 24 = 0xFF = 255`). |  
| `read_id()` returns `0x00__xx__xx__xx` | Returns `0`. |  
| `read_id()` panics/panics-unwinds | *Not the caller’s responsibility* — `lapicid` must not suppress panics (it is not `catch_unwind`). |  

**8. Responsibility Boundary**  
| Component | Responsibility |  
|-----------|----------------|  
| **`lapicid` function (generated)** |  
| • Ensure `read_id()` called *at most once* (via `FnOnce`). |  
| • Handle `present == false` early-exit. |  
| • Perform shift & cast (no extra masking needed — `u32 >> 24` is safe). |  
| **Kernel adapter (caller)** |  
| • Provide correct `present` flag (e.g., set from CPUID or MMIO probe). |  
| • Supply `read_id` that performs *actual hardware access* (e.g., volatile load). |  
| • Ensure `read_id()` is `#[no_std]`-safe (no `alloc`, no panic unless fatal). |  

**9. Typed Skeleton (to be filled)**  
```rust
pub fn lapicid(
    present: bool,
    read_id: impl FnOnce() -> u32,
) -> i32 {
    if !present {
        return 0;
    }
    let id_reg_val = read_id(); // exactly once
    // TODO: extract high byte and cast to i32
    unimplemented!()
}
```  

✅ *Next step: implement the extraction line with explicit type safety.*
