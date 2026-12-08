**Translation Brief #1: `seginit`**

1. **Objective**  
   Translate the C function `seginit` from xv6 (x86 kernel) into a Rust function that *declares and controls* GDT descriptor initialization via a user-provided writer closure, without performing low-level CPU operations directly.

2. **C Source Behavior (xv6 `seginit`)**  
   - Iterates over segment indices `1` through `4`.  
   - For each index `i`, writes two 32-bit words (high and low) to the per-CPU GDT entry at index `i`.  
   - Encodes flat, 4 GB limit, present, DPL=0/3 descriptors as per Intel manual.  
   - Order of writes:  
     - `seg1` (index 1): kernel code (type=0xA, DPL=0)  
     - `seg2` (index 2): kernel data (type=0x2, DPL=0)  
     - `seg3` (index 3): user code (type=0xA, DPL=3)  
     - `seg4` (index 4): user data (type=0x2, DPL=3)  
   - Does *not* load the GDT; only populates descriptor entries.

3. **Contract & Signature**  
   ```rust
   pub fn seginit(write: impl FnMut(usize, u8, u8)) { /* ... */ }
   ```
   - `write(index, type_bits, privilege)` is called **exactly four times**, in order:  
     | call # | index | type_bits | privilege |
     |--------|-------|-----------|-----------|
     | 1      | 1     | 0x0A      | 0         |
     | 2      | 2     | 0x02      | 0         |
     | 3      | 3     | 0x0A      | 3         |
     | 4      | 4     | 0x02      | 3         |
   - `index`: GDT entry index (1–4).  
   - `type_bits`: 4-bit segment type (0x02 = data/read-write, 0x0A = code/read-exec).  
   - `privilege`: 2-bit DPL (0 = kernel, 3 = user).

4. **Integer & Safety Rules**  
   - `index`: `usize` (target: x86, so 32-bit or 64-bit per platform; **always treat as unsigned**).  
   - `type_bits`: 4-bit field, so **valid only if `type_bits & !0xF == 0`**.  
   - `privilege`: 2-bit field, so **valid only if `privilege & !0x3 == 0`**.  
   - **No heap allocation**, no panics on valid inputs.  
   - `write` must be called *exactly* 4 times; no fewer, no more.  
   - `impl FnMut` ensures mutable capture; closure may mutate internal state.

5. **Bounds & Ownership**  
   - `write` must be invoked only with *well-formed arguments* per above tables.  
   - The caller (kernel adapter) is responsible for:  
     - Validating `index` ∈ {1,2,3,4} *before* calling `seginit`.  
     - Ensuring `seginit` is invoked once per CPU during early boot (not re-entrant).  
   - The generated `seginit` body is responsible for:  
     - Enforcing the exact tuple sequence.  
     - Checking `type_bits` and `privilege` for valid bit ranges (but not panicking—see edge cases).

6. **Edge Cases & Checks**  
   - ✅ If `type_bits` has bits outside low 4 set → **must not be written** (but in practice xv6 `seginit` writes raw bits; in Rust, *defensive check* not required for correctness of *this* function—only caller’s input matters).  
   - ✅ If `privilege` has bits outside low 2 set → **must not be written**.  
   - ❌ `write` must **not** be called more or fewer than 4 times.  
   - ❌ `write` must be called **in order** (1→2→3→4).  
   - ✅ If `write` panics, it is acceptable (Rust behavior); no recovery expected.

7. **Responsibilities**  
   - `seginit` *implementation* (this function):  
     - Encodes calls as per contract.  
     - Validates inputs locally (via `debug_assert!` or panics) if defensive coding desired, but **no runtime checks required for production correctness**.  
   - `write` closure (kernel adapter):  
     - Writes GDT entry `index` using `type_bits` and `privilege`.  
     - Handles low-level descriptor formatting (e.g., combining into 64-bit QWORD).  
     - Manages per-CPU GDT base, locking, and CPU-local state.  
     - *Must not* assume index ordering; may reorder internally if needed.

8. **Typed Skeleton (to be filled in second pass)**  
   ```rust
   pub fn seginit(mut write: impl FnMut(usize, u8, u8)) {
       // Emit calls in exact order.
       // (No loops allowed: compiler must see each call explicitly for correctness.)
       
       // TODO: Insert 4 write() calls, precisely in order.
   }
   ```

✅ Ready for second pass: fill in the four `write` calls, preserving argument exactness and ordering.
