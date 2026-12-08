**Translation Brief: `switchkvm`**

1. **Purpose & Contract**  
   Implement the kernel function `switchkvm` as specified:  
   - Takes a *virtual* address (`virtual_address: u32`) and a *kernel base* (`kernel_base: u32`)  
   - Computes and returns the corresponding *physical* address: `virtual_address - kernel_base`  
   - Must preserve all 32 bits of the result (i.e., no sign extension, no masking beyond `u32`)  
   - Behavior matches C semantics: `virtual_address - kernel_base` with *wrapping* on overflow/underflow (no panic, no exception)  
   - **No hardware interaction** in Rust: C code handles writing to `CR3`; Rust only computes the value.

2. **Control-Flow Steps**  
   - Input validation:  
     - `virtual_address` and `kernel_base` are raw `u32` — no validity checks beyond semantics (e.g., no alignment or range checks unless C does so; here, C *does not* — so Rust must not add checks).  
   - Compute: `physical = virtual_address.wrapping_sub(kernel_base)`  
   - Return `physical` as `u32`  

3. **Rust Signature**  
   ```rust
   pub fn switchkvm(virtual_address: u32, kernel_base: u32) -> u32
   ```

4. **Integer & Ownership Rules**  
   - `u32`: 32-bit unsigned integer (C-compatible: `unsigned int` or `uint32_t`)  
   - All values are owned, moved, and dropped immediately (no references needed)  
   - No `unsafe` required for the arithmetic — `wrapping_sub` is safe, and no dereferencing occurs  
   - No heap allocations, no mutability, no side effects

5. **C Behavior to Preserve**  
   - C semantics:  
     ```c
     uint32_t switchkvm(uint32_t virtual_address, uint32_t kernel_base) {
         return virtual_address - kernel_base; // wrapping, as per 2's complement u32
     }
     ```  
   - Behavior under overflow/underflow: wraps modulo 2³² (same as Rust `wrapping_sub`)  
   - Example edge cases:  
     - `virtual_address = 0x0`, `kernel_base = 0x1` → `0xFFFFFFFF`  
     - `virtual_address = 0x1`, `kernel_base = 0x0` → `0x1`  
     - `virtual_address = kernel_base` → `0x0`  
     - `virtual_address = 0xFFFFFFFF`, `kernel_base = 0x1` → `0xFFFFFFFE`

6. **Edge Cases & Checks**  
   - **No dynamic checks** (e.g., `assert!`, `debug_assert!`, bounds checks) — C code does not perform them, so Rust must match exactly.  
   - Under/overflow is *expected*, not exceptional — `wrapping_sub` is required.  
   - Input values may be any `u32`, including zero or `0xFFFF_FFFF`.

7. **Responsibility Split**  
   - ✅ **Generated function (Rust)**:  
     - Computes and returns the physical address as `u32`  
     - Uses exact `wrapping_sub` semantics  
   - ❌ **Not part of this function**:  
     - Writing to CR3 (handled by C caller)  
     - TLB invalidation, memory mapping, or cache behavior  
     - Virtual/physical address translation beyond simple subtraction  

---

**Typed Skeleton (to be filled in second pass)**  
```rust
pub fn switchkvm(virtual_address: u32, kernel_base: u32) -> u32 {
    // TODO: implement with wrapping subtraction
}
```
