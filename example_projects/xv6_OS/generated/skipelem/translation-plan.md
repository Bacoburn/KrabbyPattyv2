**Translation Brief for `skipelem` (xv6 C → Rust)**  
*Numbered for second-pass implementation*

1. **Function Signature & Contract**  
   `pub fn skipelem(path: &[u8], name: &mut [u8; 14]) -> Option<usize>`  
   - `path`: A byte slice **ending with a terminating NUL (`0u8`)**. Caller guarantees this.  
   - `name`: Fixed-size mutable buffer of 14 bytes. Unwritten suffix remains *unchanged* (i.e., only the written prefix is modified).  
   - Return: `Some(offset)` → index of the *first byte after the skipped trailing slashes* (i.e., start of next component, **inclusive of the final NUL** if component was last); `None` if no component remains (e.g., path is all slashes or ends with slash+NUL).

2. **Control-Flow Steps (Atomic, per xv6 semantics)**  
   1. **Skip leading slashes**  
      - Scan `path` from index `0`; advance while `path[i] == 0u8 / '/'`.  
      - If end-of-path (`path[i] == 0u8`) at any time → `return None`.  
   2. **Locate first component**  
      - Mark start `s = i`.  
      - Scan forward while `path[j] != '/' && path[j] != 0u8`.  
      - Let `end = j` (first slash or NUL after component).  
      - Component length: `len = end - s`.  
   3. **Copy component into `name`**  
      - If `len >= 14`: copy first 14 bytes (`path[s..s+14]`) → `name[0..14]`. **No NUL** appended.  
      - Else (`len < 14`): copy `path[s..s+len]` → `name[0..len]`, then write `name[len] = 0u8`. **Remaining bytes (`name[len+1..]`) are untouched**.  
   4. **Skip trailing slashes**  
      - Continue scanning from `end`: advance while `path[k] == 0u8 / '/'`.  
   5. **Return**  
      - Index of *first non-slash byte* (i.e., `k`).  
      - **If the component was last (i.e., `path[end] == 0u8`)**, `k` will be the NUL terminator index.  
      - Return `Some(k)`.

3. **Integer Widths & Bounds**  
   - All indices: `usize` (64-bit on x86-64, safe and standard in Rust).  
   - `DIRSIZ` = `14` (compile-time constant in Rust: `const DIRSIZ: usize = 14`).  
   - All array accesses are **bounds-checked** by Rust; use slicing to avoid out-of-bounds (e.g., `path.get(i)` or range `s..end` must be valid).  
   - `path` slice may be longer than the logical path (due to NUL termination), but only up to the first NUL is meaningful.

4. **Rust Ownership & Safety Rules**  
   - `path` is `&[u8]`: immutable, zero-copy borrow.  
   - `name` is `&mut [u8; 14]`: exclusive mutable access to buffer.  
   - **No allocation or heap usage**; pure memory manipulation.  
   - **NUL handling**: NUL in `path` is the *terminator*, not embedded data. `path` must contain at least one NUL (guaranteed by caller).  
   - **Edge safety**:  
     - Ensure `s..end` and `s..s+len` are within `path.len()` (enforced by scan).  
     - Ensure `len <= 14` when copying into `name` (by definition of `DIRSIZ`).  
     - `name[len] = 0` is safe when `len < 14` (since `len+1 ≤ 14`).

5. **Edge Cases to Explicitly Handle**  
   - `path = b"\0"` → `return None` (no component).  
   - `path = b"/\0"` or `b"///\0"` → skip slashes, detect NUL → `None`.  
   - `path = b"abc\0"` → copy `"abc"` + NUL in `name`, return `Some(3)` (index of NUL).  
   - `path = b"abcdefghijklmno\0"` (15-byte component) → copy first 14 bytes (no NUL), return `Some(14)` (index after component, before NUL).  
   - `path = b"ab/\0"` → component `"ab"`, copy `"ab\0"`, skip trailing slash, return `Some(4)` (NUL index).  
   - `path = b"ab///\0"` → component `"ab"`, skip *all* trailing slashes, return `Some(5)` (NUL index).  
   - `name` buffer untouched beyond overwritten prefix (e.g., if `len=2`, only `name[0..3]` modified).

6. **Responsibilities Split**  
   - **Callee (generated `skipelem`)**:  
     - Perform the scanning, slicing, copying, and index computation.  
     - Ensure memory safety, bounds, and exact C semantics (NUL semantics, slash skipping, truncation).  
   - **Kernel adapter (not written here)**:  
     - Provide valid `path` with NUL terminator (Rust `&[u8]` from `&CStr` or manual NUL-padded arrays).  
     - Interpret `Option<usize>` return:  
       - `Some(i)` → next `&[u8]` = `path.get(i..)?`, or `i == path.len()` → end of path.  
       - `None` → end-of-path reached; caller may treat as "no more components".  

---

**Typed Skeleton (for second-pass implementation)**  
```rust
pub fn skipelem(path: &[u8], name: &mut [u8; 14]) -> Option<usize> {
    const DIRSIZ: usize = 14;

    // Step 1: Skip leading slashes
    let mut i = 0usize;
    while i < path.len() && path[i] == b'/' {
        i += 1;
    }

    // Step 2: If at NUL (end of path), return None
    if i >= path.len() || path[i] == 0u8 {
        return None;
    }

    // Step 3: Locate component start and end
    let s = i;
    while i < path.len() && path[i] != b'/' && path[i] != 0u8 {
        i += 1;
    }
    let end = i;
    let len = end - s;

    // Step 4: Copy into name
    if len >= DIRSIZ {
        name[..DIRSIZ].copy_from_slice(&path[s..s + DIRSIZ]);
    } else {
        name[..len].copy_from_slice(&path[s..end]);
        name[len] = 0u8;
    }

    // Step 5: Skip trailing slashes
    while i < path.len() && path[i] == b'/' {
        i += 1;
    }

    // Step 6: Return offset (i = 0..=path.len(); i=path.len() is valid if last char was NUL)
    Some(i)
}
```
