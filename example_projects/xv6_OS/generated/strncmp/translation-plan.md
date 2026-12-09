**Translation Brief: `strncmp` (C → Rust)**  
*Target: `pub fn strncmp(count: usize, read: impl FnMut(usize) -> (u8, u8)) -> i32`*

---

**1. Control-flow Steps (in order)**  
1. **Early exit on `count == 0`**:  
   - If `count == 0`, return `0` immediately.  
   - *No calls to `read` are made.*

2. **Iterative pairwise comparison (i ∈ [0, count))**:  
   - For each index `i` starting at `0` up to (but not including) `count`:  
     a. Call `read(i)` → obtain `(left: u8, right: u8)`.  
     b. If `left != right`:  
        - Compute `return (left as i32) - (right as i32)`.  
     c. Else if `left == 0 && right == 0`:  
        - Return `0` (end of string match; equal up to null terminator).  
     d. Otherwise, continue to next `i`.

3. **Finish after full scan (no mismatch or early terminator)**:  
   - If loop completes without early return, return `0`.

---

**2. Exact Signature & Contracts**  
- **Name**: `strncmp`  
- **Visibility**: `pub`  
- **Parameters**:  
  - `count: usize` — *inclusive upper bound*; comparison stops *before* `i == count`.  
  - `read: impl FnMut(usize) -> (u8, u8)` — pure accessor; *must not panic*; indexing is safe (no bounds enforced by contract; caller responsible).  
- **Return type**: `i32`  
  - Signed difference: `left_as_i32 - right_as_i32`, using *unsigned-to-signed conversion* (no overflow risk: `u8` → `i32` is safe).  
  - Sign convention:  
    - `< 0` if left string < right string (lexicographically, byte-wise)  
    - `> 0` if left > right  
    - `0` if equal (including early null termination).  

---

**3. Bounds & Ownership Rules**  
- **Bounds**:  
  - Caller guarantees `read(i)` is valid for all `i < count`.  
  - Rust implementation *does not* assert bounds; caller’s `FnMut` must be safe.  
- **Ownership**:  
  - `read` is consumed mutably (since `FnMut` may mutate internal state).  
  - No heap allocation; purely functional abstraction.  
- **No undefined behavior**:  
  - All operations are well-defined; integer conversion is safe.  

---

**4. C Behavior Preserved**  
- Mimics `strncmp(s1, s2, n)` exactly:  
  - Compares up to `n` bytes.  
  - Stops early on mismatch or first null byte *in both strings*.  
  - Returns signed difference of *first differing bytes*, interpreted as *unsigned*.  
  - `n = 0` ⇒ returns `0` with zero reads.  

---

**5. Edge Cases to Check (in test coverage)**  
- `count == 0`: no `read` calls; returns `0`.  
- First pair `(0, 0)`: return `0` (not `-255` or `255`).  
- Mismatch at first index: e.g., `(b'A', b'B')` → `-1`.  
- Mismatch with high byte: `(b'\xFF', b'\x00')` → `255`.  
- Full scan with equality but no null: e.g., `count = 3`, all equal non-zero → `0`.  
- Mismatch after some equal pairs: e.g., `(b'A', b'A')`, then `(b'Z', b'X')` → `2`.  

---

**6. Responsibility Split**  
| Component          | Responsibility                                                                 |
|--------------------|--------------------------------------------------------------------------------|
| **Kernel Adapter** | Provide `read` closure that safely maps virtual/physical indices to byte pairs (e.g., from `s1[i]`, `s2[i]`); may enforce bounds/validity. |
| **Generated Function** | Implement core logic per spec: loop, comparison, early exits, unsigned-to-signed conversion, return. |

---

**Typed Skeleton**  
```rust
pub fn strncmp(
    count: usize,
    mut read: impl FnMut(usize) -> (u8, u8),
) -> i32 {
    // TODO: implementation
}
```
