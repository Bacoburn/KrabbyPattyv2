**Translation Brief: `lapiceoi` → Rust**

1. **C Behavior to Preserve**  
   - The function must check if the local APIC is present (via `present` parameter).  
   - If present:  
     - Write `0` to the Local APIC End-of-Interrupt (EOI) register.  
     - *Exactly once* — do not duplicate or omit the write.  
   - If not present:  
     - Do nothing.  
   - Side effect: writing to the APIC EOI register is non-idempotent in intent (though writing `0` is safe and idempotent in hardware), but the *callback semantics* require exactly one execution of `acknowledge`.

2. **Rust Signature**  
   ```rust
   pub fn lapiceoi(present: bool, acknowledge: impl FnOnce())
   ```
   - `present: bool` — maps to C `int present` (0/1 → false/true).  
   - `acknowledge: impl FnOnce()` — corresponds to C callback that performs the EOI write.  
   - Return type: `()` (no return, like C `void`).

3. **Ownership & Borrowing Rules**  
   - `acknowledge` is consumed (`FnOnce`) and called *at most once*.  
   - No aliases, no re-entry: `acknowledge` must not be held beyond the call site.  
   - Interior mutability not required: `acknowledge` is invoked exactly once by the caller, and no further mutation is needed.

4. **Bounds / Edge Cases to Check**  
   - `present == false` → must *not* call `acknowledge()`.  
   - `present == true` → *must* call `acknowledge()` exactly once.  
   - No need to check for NULL/function-pointer validity — Rust’s `FnOnce` abstraction ensures this at compile time.  
   - Hardware correctness is delegated to the callback (`acknowledge`), but **the kernel adapter (not the generated function) must ensure**:  
     - `acknowledge()` actually performs the APIC EOI write (`*(volatile u32*)0xFEE000B0 = 0;` or equivalent).  
     - This write uses correct physical/virtual mapping and alignment (not the function’s concern).  
   - The function itself must be `#[no_mangle]` and `unsafe`-free *at the Rust level*, though its usage may require unsafe context (handled by adapter).

5. **Control-Flow Steps (Rust Implementation Skeleton)**  
   1. Evaluate `present`.  
   2. If `true`, invoke `acknowledge()`.  
   3. Else, return `()`.  

6. **Typed Skeleton (Body to be implemented in second pass)**  
   ```rust
   // Invariant: `present` is a valid boolean (C `int` → `bool`).
   // Safety: `acknowledge()` is guaranteed to be called exactly once if `present` is true.
   pub fn lapiceoi(present: bool, acknowledge: impl FnOnce()) {
       // [TODO: implement control flow]
   }
   ```

7. **Responsibilities Split**  
   - **Generated function (`lapiceoi`)**:  
     - Correct branching (`if present`).  
     - Ensure `acknowledge()` is called ≤1 time.  
     - No memory safety violations.  
   - **Kernel adapter (caller)**:  
     - Provide a correct `acknowledge` closure (e.g., `|| { eoi_write(); }`).  
     - Ensure `present` reflects hardware reality (e.g., via CPUID/MP table).  
     - Handle physical mapping of APIC registers *outside* this function.

8. **Non-requirements**  
   - No error handling (C version has no return code).  
   - No locking (assumes single-core or preemption disabled during call — handled at higher level).  
   - No `unsafe` inside `lapiceoi` (unless `acknowledge` internally uses `unsafe`, but that’s orthogonal).

Proceed to second pass to implement the body.
