**Translation Brief #1: `isdirempty` → Rust**

---

### 1. **Target Function Signature**

```rust
pub fn isdirempty(
    size: u32,
    mut read_inum: impl FnMut(u32) -> Option<u16>,
) -> Result<bool, ()>
```

- `size`: directory inode size (in bytes), read from `dp->size`.
- `read_inum`: closure provided by the C adapter; accepts an *offset* (bytes), returns `Some(ino)` for a full entry, `None` for short read.
- Return type `Result<bool, ()>`:
  - `Ok(true)`  → directory is empty (no live entries).
  - `Ok(false)` → directory contains at least one live entry.
  - `Err(())`   → read error (only if short read occurs *before* a live entry is found).

---

### 2. **Control-Flow Steps (Exact Algorithm)**

1. **Early exit for trivial sizes**  
   If `size <= 32`, skip loop and return `Ok(true)`.  
   *(Reason: no entries beyond `.` and `..` exist.)*

2. **Loop over entries**  
   Iterate `offset` as `u32` in increments of `16` (size of `struct dirent`):  
   ```
   for offset in (32..size).step_by(16)
   ```
   - Stop immediately when:
     - A short read occurs (`read_inum(offset)` returns `None`).
     - A nonzero inode is found (`Some(ino) where ino != 0`).

3. **Callback contract**  
   - `read_inum(offset)`:
     - Must be called *only* at `offset ∈ {32, 48, 64, ...}`.
     - Returns `Some(u16)` only if a full 16-byte `struct dirent` is read.
     - Returns `None` if the read was short (i.e., <16 bytes).
   - **Important**: Short read at *any* offset → return `Err(())`.  
     Do *not* continue after a short read—even if later slots might be unused.

4. **Entry semantics**  
   - `Some(0)` ⇒ unused slot → continue loop.  
   - `Some(n)` where `n ≠ 0` ⇒ live entry ⇒ return `Ok(false)` immediately.  
   - Loop exhaustion (all slots read as `Some(0)` or no slots to read) ⇒ return `Ok(true)`.

5. **No extra reads**  
   - After first `None` or nonzero `inum`, *no further* `read_inum` calls are made.

---

### 3. **Integer Widths & Types**

| Field               | Type      | Notes                                     |
|---------------------|-----------|-------------------------------------------|
| `size`              | `u32`     | As in xv6 (`dp->size`).                   |
| `offset`            | `u32`     | Byte offset; increments by 16.            |
| `inum` (returned)   | `u16`     | As in xv6 (`de.inum` is `ushort` = `u16`).|
| Loop counter        | `u32`     | Ensures compatibility with 32-bit offsets.|
| `DIRSIZ` (14)       | not used  | Implementation detail only; slot size = 16.|

---

### 4. **Bounds, Ownership, and Safety Rules**

- **Bounds**  
  - Loop must strictly respect `offset < size`.  
  - `offset + 16` need not be < `size`; only `offset` needs to be < `size`.  
    *(This matches `readi`’s semantics: partial reads are allowed only at EOF.)*

- **Ownership**  
  - `read_inum` is a mutable borrow (via `FnMut`).  
  - No heap or file descriptor aliasing: adapter holds all I/O state.

- **Safety**  
  - No `unsafe` in this function — all logic is pure control flow + closure calls.  
  - `Err(())` is a *fatal read error*, not a recoverable I/O error.

---

### 5. **Edge Cases to Handle Explicitly**

| Case                                      | Required Behavior                         |
|-------------------------------------------|-------------------------------------------|
| `size == 0`                               | `Ok(true)` (no entries beyond offset 32) |
| `size == 32`                              | `Ok(true)` (no slots to check)           |
| `size == 40` → check offset 32 only       | Must read at offset 32; short read → `Err(())` |
| `read_inum(32)` returns `None`            | `Err(())`                                 |
| `read_inum(32)` returns `Some(0)`         | Continue to offset 48 (if `size > 48`)    |
| `read_inum(32)` returns `Some(5)`         | `Ok(false)`                               |
| Short read at offset 48, *after* 32 is OK | `Err(())`                                 |
| Size not multiple of 16 (e.g., 50)        | Loop only at 32, 48 (since 48 < 50, 64 ≥ 50) |

---

### 6. **Adapter Responsibilities (C side)**

- ✅ Holds inode lock during entire call.
- ✅ `read_inum(offset)` must:
  - Attempt to read 16 bytes starting at `offset`.
  - Return `Some(inum)` if *all 16 bytes* read successfully.
  - Return `None` if any byte short (even 1 byte missing).
- ✅ Panics *on read error* (i.e., when `read_inum` returns `None`), but:
  - Rust side returns `Err(())`, and the C caller *relies* on this to abort.  
    So: if `Err(())` is returned, the adapter **must** panic with the original error message.

> **Note**: This Rust function is *not* allowed to panic — panic is reserved for the adapter.  
> Hence: `Err(())` is the only way to signal “readi failed”.

---

### 7. **Typed Skeleton (to be filled in second pass)**

```rust
pub fn isdirempty(
    size: u32,
    mut read_inum: impl FnMut(u32) -> Option<u16>,
) -> Result<bool, ()> {
    // Step 1: early return for trivial sizes
    if size <= 32 {
        return Ok(true);
    }

    // Step 2: iterate offsets 32, 48, ... < size
    let mut offset: u32 = 32;
    while offset < size {
        // Step 3: read entry
        match read_inum(offset) {
            Some(0) => { /* unused slot — continue */ }
            Some(_) => return Ok(false), // live entry found
            None => return Err(()),      // short read
        }

        // Step 4: advance offset
        offset = offset.checked_add(16).expect("offset overflow");
    }

    // Step 5: all slots visited and unused
    Ok(true)
}
```

> 🔍 **Fixes needed in implementation**:  
> - Use `checked_add` to avoid overflow (infinite loop or panic otherwise).  
> - Ensure `offset < size` before each `read_inum`.  
> - No `unsafe` required.

Let me know when you’re ready for the second pass to fill in/fix this skeleton.
