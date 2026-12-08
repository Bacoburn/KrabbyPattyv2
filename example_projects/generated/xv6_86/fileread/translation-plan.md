**Translation Brief for `fileread` and `advance_file_offset`**  
*Target: Small C-to-Rust kernel function translation for xv6 x86 (no std, no alloc, no panics)*

---

### 1. **High-level Goal**
Translate the xv6 `fileread` function into two Rust functions:  
- `fileread`: Pure dispatch logic (no direct I/O, no unsafe memory access).  
- `advance_file_offset`: Pure arithmetic with explicit overflow semantics.  

The adapter (caller of `fileread`) is responsible for:
- Providing the `readable`, `kind`, and callbacks with captured buffer/count.
- Handling the `Ok(-1)`, `Ok(n)`, `Err(())` return value (e.g., mapping `Err(())` → kernel panic in C terms).
- Preserving all memory safety and lock discipline.

---

### 2. **Control-Flow Steps (in order)**

1. **Check readability**  
   - If `readable == false`, return `Ok(-1)` *immediately* — do **not** invoke either callback.

2. **Dispatch on `kind`**  
   - If `kind == FD_PIPE (1)` → invoke `read_pipe()` *exactly once* and return `Ok(<result>)`.  
   - If `kind == FD_INODE (2)` → invoke `read_inode()` *exactly once* and return `Ok(<result>)`.  
   - Else (unsupported `kind`) → return `Err(())`.

3. **Callback semantics**  
   - `read_pipe()` / `read_inode()` each capture the I/O buffer and length (`addr`, `n`).  
   - The inode callback (`read_inode`) holds the inode lock *during* its execution and handles offset update *under lock* (per C code: `f->off += r` is done inside `readi`, not by `fileread`).  
   - `fileread` itself is *not* responsible for offset mutation — only for dispatch and result propagation.

4. **Result propagation**  
   - Return the *signed* `i32` result from the callback *unchanged* inside `Ok`.  
   - Only `Ok` is used for valid reads (`-1` indicates read error/closed pipe, `0` EOF, `>0` bytes read).  
   - `Err(())` is *only* returned for unsupported `kind`, never for I/O failures.

---

### 3. **`advance_file_offset` behavior**
- **Inputs**:  
  - `offset: u32` — current file offset (unsigned).  
  - `result: i32` — return value from the callback (`read_inode`).  
- **Logic**:  
  - If `result > 0`: compute `offset.wrapping_add(result as u32)` (i.e., wrap on overflow — matches C unsigned arithmetic).  
  - Otherwise (`result <= 0`): return `offset` unchanged.  
- **Return**: `u32` — updated offset.

> **Note**: `advance_file_offset` is *not* called by `fileread` in Rust. It models the *effect* of the `f->off += r` line in C. The caller (e.g., `readi` or the adapter) must call it *after* the inode I/O completes, if needed.

---

### 4. **Rust Signatures & Constraints**

#### `fileread`
```rust
pub fn fileread(
    readable: bool,
    kind: i32,
    read_pipe: impl FnOnce() -> i32,
    read_inode: impl FnOnce() -> i32,
) -> Result<i32, ()>
```
- **No unsafe code** — only pure function + closures.
- **C-to-Rust mapping**:
  - `f->readable` → `readable: bool`.
  - `f->type` → `kind: i32`.
  - `piperead(...)` / `readi(...)` → passed as `read_pipe` / `read_inode`.
- **Error handling**:
  - `Err(())` represents *unsupported kind* only — maps to `panic("fileread")` in C.
  - No allocation, no heap, no `std`.

#### `advance_file_offset`
```rust
pub fn advance_file_offset(offset: u32, result: i32) -> u32
```
- **No side effects**, pure arithmetic.
- Uses `wrapping_add` (compile-time `wrapping_add` for `u32` is safe and deterministic).
- Input/output widths: `u32`, `i32` — *exactly as in C*.

---

### 5. **Bounds, Ownership & Safety Rules**

| Aspect | Rule |
|--------|------|
| **Callback capture** | Callbacks must capture `addr`, `n` *by value* (e.g., `move` closures). |
| **Lock discipline** | `read_inode` must assume inode lock is held (adapter enforces via scoping — Rust cannot enforce, but signature enforces ordering). |
| **Integer widths** | `i32`, `u32`, `bool` — no implicit casts. |
| **Overflow** | `advance_file_offset` uses `wrapping_add`; `fileread` never does arithmetic. |
| **Unwrap** | `fileread` *must not* `unwrap` callbacks — it returns their `i32` *unchanged*. |
| **Zero/negative results** | `read_pipe`/`read_inode` may return `0` (EOF), `-1` (error), etc. `fileread` preserves all. |

---

### 6. **Responsibilities**

| Component | Responsibility |
|-----------|----------------|
| **`fileread` function** | Dispatch, readability check, callback invocation, result forwarding. |
| **`advance_file_offset` function** | Pure unsigned arithmetic update (models `f->off += r`). |
| **Adapter (caller)** | - Supplies `readable`, `kind`, callbacks.<br>- Holds inode lock during `read_inode`.<br>- Applies `advance_file_offset` *after* `read_inode` completes.<br>- Maps `Err(())` → kernel panic (C). |
| **`read_pipe`/`read_inode` callbacks** | Perform actual I/O, return `i32`. |

---

### 7. **Typed Skeleton (`fileread` only)**

```rust
pub fn fileread(
    readable: bool,
    kind: i32,
    read_pipe: impl FnOnce() -> i32,
    read_inode: impl FnOnce() -> i32,
) -> Result<i32, ()> {
    // Step 1: Check readability
    // Step 2: Dispatch on kind
    // Step 3: Return Ok or Err as specified
}
```

> **Body omitted per instructions** — implementation left for second pass.

---

Ready for second pass to fill the body and validate edge cases (e.g., `kind == 0`, `kind == 3`, etc.).
