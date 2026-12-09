**Translation Brief #1: `dirlookup` (xv6 C → Rust)**  
*Goal: Provide a pure, safe, stateless Rust translation of `dirlookup` that preserves semantics, control flow, and error handling, while delegating kernel responsibilities to an external adapter.*

---

### **1. Control-Flow Steps (Preserve Exact C Behavior)**

1. **Input Validation**  
   - `size`: Directory size in bytes (u32). Scanning stops at `off < size`.  
   - `name`: Fixed-length 14-byte array (`[u8; 14]`). *No NUL-termination assumption.*  
   - `read_entry`: Mutable closure accepting an `off: u32`, returning `Option<(u16, [u8; 14])>` — `None` on short read (e.g., <16 bytes read).  
     - *Must* be called at offsets `0, 16, 32, ...` (i.e., `off += 16`), exactly as `sizeof(struct dirent)` = 16 on xv6.

2. **Scan Loop**  
   - Iterate `off` from `0` to `< size`, in steps of `16` (dir entry size).  
   - At each offset:  
     a. Call `read_entry(off)`.  
     b. If `None` → **immediately return `Err(())`** (mirrors `panic("dirlookup read")`).  
     c. If `Some((inum, name))`:  
        - If `inum == 0` → skip (continue loop).  
        - Else → compare with `name` using `namecmp`.  
        - If `namecmp(name, &entry_name) == 0`:  
          - **Return `Ok(Some((off as u32, inum)))`**  
     d. Else (no match) → continue.

3. **No Match**  
   - After full scan → return `Ok(None)`.

4. **No Early Exit on `panic`/`iget`**  
   - *Do not* implement `panic`, `iget`, or output-pointer assignment (`*poff`). These are kernel adapter responsibilities.

---

### **2. Types & Integer Widths (Strict xv6 Compliance)**

| C Type       | Rust Type | Notes                                  |
|--------------|-----------|----------------------------------------|
| `uint`       | `u32`     | `off`, `size`, `inum`                  |
| `ushort`/`inum` | `u16`   | `de.inum` is `ushort` (xv6: 16-bit)   |
| `char[14]`   | `[u8; 14]`| Fixed-size, no NUL termination.       |
| `uint* poff` | *not in Rust* | Adapter writes to output if needed. |

- **All offsets `off`** are `u32`, but *entry size is 16 bytes*, so safe increment: `off + 16` never overflows if `size <= 2^32`, and `off` stays in range `[0, size)`.

---

### **3. Bounds & Safety Rules**

- **Loop Bounds**: `off` must be `< size`. Use `std::iter::successors` or `for off in (0..size).step_by(16)` — but `step_by` is `usize`, so cast `off` to `u32` after conversion.  
  - Safer: `let mut off: u32 = 0; while off < size { ... off += 16; }`

- **`read_entry` contract**:  
  - Returns `None` *only* on short read (not EOF at exact boundary — xv6 `readi` returns <16 on short read).  
  - Must be called *exactly* at each 16-byte offset.

- **Ownership**: `name` is borrowed; `read_entry` may mutate internal state (hence `FnMut`). No heap allocation.

- **`namecmp`**: Assumed in scope as `fn namecmp(a: &[u8], b: &[u8]) -> i32` → compare first 14 bytes lexicographically (like `strncmp(s, t, 14)`).

---

### **4. Error Handling**

| C Behavior                         | Rust Translation               |
|------------------------------------|--------------------------------|
| `panic("dirlookup read")` on short read | `Err(())`                     |
| `return 0` on no match             | `Ok(None)`                    |
| Match → `iget(...)` (ignored)      | `Ok(Some(...))`               |

- No `Result` for `namecmp` — `namecmp == 0` → match.

---

### **5. Responsibilities Split**

| Component               | Handles                                    |
|-------------------------|--------------------------------------------|
| **Rust `dirlookup`**    | Scanning logic, `read_entry` calls, `namecmp`, offset/inum extraction |
| **Kernel Adapter**      | Locking (`dp`), `panic`, `iget`, `poff` write, I/O (`readi`), inode refcount |

---

### **6. Typed Skeleton**

```rust
pub fn dirlookup<F>(
    size: u32,
    name: &[u8; 14],
    mut read_entry: F,
) -> Result<Option<(u32, u16)>, ()>
where
    F: FnMut(u32) -> Option<(u16, [u8; 14])>,
{
    // 1. Initialize loop counter
    let mut off: u32 = 0;

    // 2. Scan directory entries (16 bytes each)
    while off < size {
        // 3. Read entry
        let (inum, entry_name) = match read_entry(off) {
            Some(e) => e,
            None => return Err(()),
        };

        // 4. Skip zero inode
        if inum == 0 {
            off += 16;
            continue;
        }

        // 5. Compare name
        if unsafe { namecmp_core(name, &entry_name) } == 0 { // stubbed below
            // 6. Match: return (offset, inode)
            return Ok(Some((off, inum)));
        }

        // 7. Advance
        off = off.checked_add(16).unwrap_or(size); // overflow-safe increment
    }

    // 8. No match found
    Ok(None)
}

// Stub for namecmp logic (provided by harness)
unsafe fn namecmp_core(a: &[u8; 14], b: &[u8; 14]) -> i32 {
    // Harness provides actual `namecmp`
    0 // placeholder
}
```

> **Note**: Replace `namecmp_core` with a call to the external `namecmp(name, &entry_name)` (as stated, it’s in scope). Use raw `namecmp` without unsafe if the harness exports it safely. Avoid `checked_add` if `size < 2^32 - 16`, but include for robustness.

---

**Next Pass**: Implement body of `dirlookup` using the harness-provided `namecmp` (avoid `unsafe` if `namecmp` is safe), handle loop increment without overflow, and verify edge cases (e.g., `size = 0`, `size = 15`, `size = 16`).
