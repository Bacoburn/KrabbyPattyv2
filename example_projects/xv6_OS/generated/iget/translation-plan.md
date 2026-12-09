**Translation Brief: `iget` from xv6 C to Rust**

1. **Function Signature (Rust)**  
   ```rust
   pub fn iget(
       dev: u32,
       inum: u32,
       capacity: u32,
       inspect: impl FnMut(u32) -> (i32, u32, u32),
   ) -> Option<(u32, bool)>
   ```
   - `dev`, `inum`, `capacity`: 32-bit unsigned integers (`u32`), matching `uint` in xv6.  
   - `inspect`: a mutable closure taking a slot index (`u32`, *not* a pointer) and returning a tuple:  
     - `(ref_count, cached_dev, cached_inum)` where:  
       - `ref_count` is `i32` (to permit negative values as in Rust, though xv6 uses `ref > 0`; we preserve signedness for fidelity),  
       - `cached_dev`, `cached_inum` are `u32`.  
   - Return: `Option<(u32, bool)>` — `(slot_index, was_hit)`.

2. **Control-Flow Steps**  
   1. If `capacity == 0`, skip all logic: return `None`.  
   2. Initialize `first_empty: Option<u32> = None`.  
   3. Iterate `i` from `0` to `capacity - 1` (inclusive), in *ascending* order.  
      - For each `i`, call `inspect(i)`. Let the result be `(ref, dev_c, inum_c)`.  
      - **Hit check**: If `ref > 0 && dev_c == dev && inum_c == inum`, return `Some((i as u32, true))`.  
      - **Empty-slot tracking**: If `ref == 0 && first_empty.is_none()`, set `first_empty = Some(i as u32)`.  
        - *Do not* break or skip further iterations — keep scanning for a hit.  
        - *Ignore* negative `ref`, stale identities, or other edge cases beyond the above.  
   4. After loop:  
      - If `first_empty.is_some()`, return `Some((first_empty.unwrap(), false))`.  
      - Else, return `None`.

3. **Edge Cases & Bounds Checks**  
   - `capacity == 0`: abort iteration early, return `None`.  
   - `ref` negative: treated as not a hit (`ref > 0` fails) and not empty (`ref == 0` fails).  
   - `ref == 0` but stale identity: recorded as candidate empty slot only if not yet seen; not treated as hit.  
   - Slot indices: `0 ≤ i < capacity`, all `i` passed to `inspect` must be `< capacity`.  
   - No over/underflow: Rust’s checked arithmetic is not needed (indexing is up to `capacity`, which is `u32` but constrained to valid array bounds in caller context).  
   - Caller guarantees `inspect` closure never panics or misbehaves on index `0..capacity`.

4. **Ownership & Safety Rules**  
   - `inspect` is `FnMut`, so mutable capture is allowed — matches C’s side-effecting `inspect` semantics (e.g., printing, logging, or mutation outside the cache state).  
   - No heap allocation or pinning required: indices are *values*, not pointers.  
   - Return value is *only* the slot index and hit status — **the Rust function does not mutate state**. It is *purely observational/querying*.  
   - The *adapter* (not this function) will later call a *separate* mutating routine (e.g., `update_slot(index, dev, inum, ref = 1)` or `increment_ref(index)`) based on the returned `(index, hit)`.  
   - This function must not panic: all behavior is bounded by inputs.

5. **Responsibility Separation**  
   - **This `iget` function**:  
     - Scans slots via `inspect`, decides *where* and *whether* to reuse/hit.  
     - Does *not* lock, panic, or mutate cache state.  
     - Does *not* handle `ref` increment or initialization — those are adapter responsibilities.  
   - **Kernel adapter (calling context)**:  
     - Holds spin lock (precondition: `acquire(&icache.lock)` is done *before* calling this).  
     - After receiving `Some((idx, true))`: must call `ref_inc(idx)` (e.g., via closure or raw store).  
     - After `Some((idx, false))`: must initialize slot `idx` with `(dev, inum, ref=1, valid=0)`.  
     - On `None`: panic (as C does: `panic("iget: no inodes")`).  
   - **No bounds or null-pointer checks inside this function** — caller ensures `capacity` is plausible and `inspect` is safe.

6. **Typed Skeleton (Body to be filled in second pass)**  
   ```rust
   pub fn iget(
       dev: u32,
       inum: u32,
       capacity: u32,
       mut inspect: impl FnMut(u32) -> (i32, u32, u32),
   ) -> Option<(u32, bool)> {
       // TODO: implement control flow per brief
   }
   ```
