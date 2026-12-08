**Translation Brief #1: `dirlink` Function**

This brief describes how to translate the xv6 `dirlink` kernel function from C to Rust, respecting the ABI contract, memory safety, and behavioral semantics. It assumes a kernel adapter has already performed the `dirlookup` (name existence check) and holds the directory inode lock. The Rust function is a pure, side-effect-free logic function; all I/O, locking, and transactional work remain in the adapter.

---

### **1. Function Signature (Rust)**

```rust
pub fn dirlink(
    size: u32,                   // directory size in bytes (u32)
    name: &[u8; 14],            // zero-padded name, as in C (exactly 14 bytes)
    inum: u32,                  // target inode number (u32)
    already_exists: bool,       // whether name was found in dirlookup (bool)
    read_inum: impl FnMut(u32) -> Option<u16>, // reads 16-byte block, returns Some(low 16 bits) or None
) -> Result<Option<(u32, [u8; 16])>, ()>
```

- **Return value semantics**:
  - `Err(())`: A short read occurred (i.e., `read_inum(off)` returned `None` at some `off < size`).
  - `Ok(None)`: Name already exists — no insertion needed (`already_exists == true`).
  - `Ok(Some((offset, entry)))`: Successful insertion at `offset`, with 16-byte encoded entry (see encoding).

---

### **2. Control-Flow Steps (Numbered)**

1. **Early exit on existing entry**  
   If `already_exists` is `true`, immediately return `Ok(None)`. Do *not* invoke `read_inum`.

2. **Iterate over directory slots (offsets `0, 16, 32, ..., size - 16`)**  
   Use a loop variable `off: u32`, starting at `0`, incrementing by `16` (size of `dirent`), stopping when:
   - `off >= size`, *or*
   - A free slot is found (see step 4), *or*
   - A short read occurs (see step 5).

3. **Invoke `read_inum(off)`**  
   - Pass `off` as the byte offset into the directory (u32).
   - `read_inum(off)` returns `Option<u16>`:
     - `Some(low16)` if a full 16-byte directory entry was read,
     - `None` if only a *partial* record could be read (e.g., short read, or offset beyond EOF).

4. **Handle read result**  
   - If `read_inum(off).is_none()`:  
     → Immediately return `Err(())`.
   - If `read_inum(off).is_some(low16)`:
     - If `low16 == 0`: slot is free → break and use this offset (step 6).
     - Else: continue loop.

5. **Append offset logic**  
   If the loop finishes *without breaking* (i.e., no free slot found, or directory is empty but size > 0), use `off = size` as the append offset (the next slot).

6. **Encode entry (always at selected `off`)**  
   Construct a `[u8; 16]` entry:
   - Bytes `[0..2]`: `low16 = inum as u16`, stored **little-endian**:
     ```rust
     entry[0] = (inum as u16) as u8;
     entry[1] = ((inum as u16) >> 8) as u8;
     ```
   - Bytes `[2..16]`: copy `name` (14 bytes) verbatim (already zero-padded per C `strncpy`).

7. **Return result**  
   Return `Ok(Some((off as u32, entry)))`.

---

### **3. Type & Bounds Rules**

| Type / Field        | Width / Constraint                     | Origin / Reason |
|---------------------|----------------------------------------|----------------|
| `size`              | `u32`, multiple of 16 (C invariant)   | Directory size (aligned to `dirent` size) |
| `name`              | `[u8; 14]`, zero-padded if short      | `struct dirent.name[DIRSIZ]`, `DIRSIZ = 14` |
| `inum`              | `u32`, but only low 16 bits stored     | Inode numbers in xv6 ≤ 65535 (u16); `de.inum` is `uint` (u32 in kernel), but only 16 bits used |
| `entry`             | `[u8; 16]`                             | Exact size of `struct dirent` (2 + 14 bytes) |
| Offsets             | `u32` in `[0, size]`                   | `off` increments by 16; max `size` (append) |
| `read_inum(off)`    | `off` < `size` during loop; may be `size` at end | Must be valid for `off + 16 <= size + 16`, but callee only reads up to 16 bytes |

---

### **4. Ownership & Safety Rules**

- `read_inum` is **pure**: must not mutate global state or rely on mutable state (adapter will manage I/O).
- `name` is borrowed immutable; no copying beyond the 16-byte `entry` buffer.
- No heap allocation in function; all stack or `impl FnMut`-managed.
- `Err(())` used for *unrecoverable I/O error* (short read); no recovery attempted.

---

### **5. Edge Cases & Invariants to Check**

| Case | Handling |
|------|----------|
| `already_exists == true` | Return `Ok(None)` before *any* I/O. |
| `size == 0` | Loop body never runs; `off` remains `0`; return append at `0` (i.e., first slot). |
| All slots occupied (`size > 0`, no `inum == 0`) | Loop ends with `off == size`; append at `size`. |
| `read_inum(off)` returns `None` *at* `off < size` | Return `Err(())` immediately — no partial writes. |
| `inum > u16::MAX` (e.g., ≥ 65536) | **Bug** per C code: only low 16 bits stored. Adapter *must not* pass `inum > 65535`. (Rust code does not enforce, but contractually assume `inum < 65536`.) |
| `name` not null-terminated | Not applicable: `name: &[u8;14]` is raw bytes, no terminator assumed. |

---

### **6. Responsibilities**

| Responsibility | Who Handles |
|----------------|-------------|
| Directory lock (exclusive) | Adapter (Rust side, not this function) |
| Name existence check (`dirlookup`) | Adapter (sets `already_exists`) |
| Inode I/O (read/write of directory block) | Adapter via `read_inum` and caller’s write logic |
| Transaction rollback / commit | Adapter |
| Reference counting (`iput`, `iget`) | Adapter |
| Panic messages / error logging | Adapter (Rust function returns `Err(())`; caller prints/log) |
| `dirlink` logical search + encoding | **This function only** |

---

### **7. Typed Skeleton (Body Left Blank)**

```rust
pub fn dirlink(
    size: u32,
    name: &[u8; 14],
    inum: u32,
    already_exists: bool,
    mut read_inum: impl FnMut(u32) -> Option<u16>,
) -> Result<Option<(u32, [u8; 16])>, ()> {
    // TODO: implement per brief
}
```

✅ **Ready for second pass.**
