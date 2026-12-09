**Translation Brief #1: `namecmp` (xv6-style string comparison)**

1. **Purpose & Contract**  
   Implement `pub fn namecmp(left: &[u8; 14], right: &[u8; 14]) -> i32` as a drop-in replacement for xv6’s `namecmp`, which delegates to `strncmp` over 14-byte directory names.  
   - Behavior must exactly match the C implementation on x86 (i.e., little-endian, `uchar` = `u8`, `int` → `i32`).  
   - Compares up to **14 bytes**, stopping early only if either byte is `0` (NUL terminator) *or* values differ.  
   - Differences are reported as `(left_byte as i32) - (right_byte as i32)` — *always*, even at NUL.  
   - Full equality (including 14 identical non-NUL bytes, or 14-byte suffixes after early NUL) yields `0`.  
   - Bytes *after* an early NUL are **irrelevant** — only bytes up to the first NUL in *either* input, or 14 bytes, are compared.

2. **Control-flow Steps (Mimicking `strncmp`)**  
   For `i` in `0..14`:  
   - Load `l = left[i]`, `r = right[i]`.  
   - If `n == 0` (i.e., `i == 14`), return `0`. *(handled by loop bounds)*  
   - Else if `l == 0 || l != r`, break the loop (early exit).  
   - Else (equal & non-zero), continue.  
   After the loop, compute and return `(l as i32) - (r as i32)`.

3. **Rust Signature & Types**  
   - `pub fn namecmp(left: &[u8; 14], right: &[u8; 14]) -> i32`  
   - `i32` for return: matches `int` on 32-bit x86; no overflow risk since `u8 - u8 ∈ [-255, 255]`.  
   - Array bounds fixed at `14` — no dynamic size.  
   - Ownership: pure function, immutable borrows (no mutation, no allocation).

4. **Bounds & Safety**  
   - Indexing `left[i]`, `right[i]` for `i < 14` is safe (array length = 14).  
   - No UB: uses only safe Rust operations (`[u8; 14]` is `Copy`, no pointer tricks).  
   - Must not assume null-termination beyond 14 bytes — only bytes `0..14` are examined.

5. **Edge Cases to Validate**  
   | Scenario | Expected Result | Reason |
   |---|---|---|
   | `left = [0; 14]`, `right = [0; 14]` | `0` | identical NULs |
   | `left = [b'a', 0, ...]`, `right = [b'a', 0, ...]` | `0` | equal up to first NUL, rest irrelevant |
   | `left = [b'a', 0, ...]`, `right = [b'a', b'b', ...]` | `0` | stops at first NUL (`left[1] == 0`), `right[1]` ignored |
   | `left = [b'a', b'b', ...]`, `right = [b'a', b'c', ...]` | `b'b' - b'c' = -1` | diff at index 1 |
   | `left = [b'a', b'b', 0, ...]`, `right = [b'a', 0, ...]` | `b'b' - 0 = 98` | diff at index 1: non-zero vs NUL |
   | Full 14-byte mismatch (no NULs) | `left[13] as i32 - right[13] as i32` | compare last byte |

6. **Kernel Adapter Responsibilities**  
   - Provide the fixed `[u8; 14]` arrays (e.g., from `dirent.d_name`).  
   - Ensure arrays are *not* null-terminated beyond index 13 (they aren’t — xv6 uses fixed 14-byte names).  
   - Caller must guarantee arrays are valid (Rust borrow rules, no dangling pointers).

7. **Generated Function Responsibilities**  
   - Implement the loop *exactly* as described (no short-circuit on NUL unless `l == 0`).  
   - Compute difference *only* on the first non-matching or terminating byte.  
   - Return signed `i32` (no `u32` cast).  
   - Must be `#[inline]` (likely, but not required here — leave to caller).

---

### Typed Skeleton (Body to be filled in Pass #2)

```rust
pub fn namecmp(left: &[u8; 14], right: &[u8; 14]) -> i32 {
    // TODO: implement loop over i: 0..14, comparing bytes,
    // breaking on mismatch or first zero in either,
    // returning (left[i] as i32) - (right[i] as i32) at break.
    // If loop completes without break, return 0.
}
```
