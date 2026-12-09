**Translation Brief #1: `filewrite` → Rust**

> **Goal**: Translate the xv6 `filewrite` C function into a safe Rust function with strict behavioral guarantees, preserving control flow, error semantics, and side-effect boundaries.

---

### **1. Control-Flow Steps (Ordered)**

| Step | Condition / Action | C Equivalent | Rust Implementation Notes |
|------|--------------------|--------------|--------------------------|
| **0** | **Entry & Early Exit (non-writable)** | `if(f->writable == 0) return -1;` | `if !writable { return Ok(-1); }` |
| **1** | **Pipe case** | `if(f->type == FD_PIPE) return pipewrite(...);` | `if kind == 1 { return Ok(write_pipe()); }` |
| **2** | **Inode case (kind == 2)** | `if(f->type == FD_INODE) { ... }` | Body per steps 3–7 |
| **3** | **Invalid file** | `panic("filewrite")` for other types | `return Err(WriteError::InvalidFile)` |
| **4** | **Zero/negative count guard** | `while(i < n)` loop skipped if `n <= 0` | Skip loop entirely if `count <= 0` |
| **5** | **Chunked write loop** | `while(i < n) { n1 = min(n-i, max); ... }` | Loop while `completed < count`; compute `requested` as `min(count - completed, max_chunk)` |
| **6** | **Callback call & result handling** | `r = writei(...); if(r<0) break; if(r!=n1) panic(...); i+=r;` | Call `write_chunk(offset, requested)`; check sign & equality; break on `<0`, `Err(ShortWrite)` on mismatch |
| **7** | **Final result** | `return i == n ? n : -1;` | After loop: `if completed == count { Ok(count) } else { Ok(-1) }` |

---

### **2. Function Signature & Types**

| Component | Requirement |
|----------|-------------|
| **Name** | `filewrite` |
| **Visibility** | `pub` |
| **Args** | `writable: bool`, `kind: i32`, `count: i32`, `max_chunk: i32`, `write_pipe: impl FnOnce() -> i32`, `write_chunk: impl FnMut(i32, i32) -> i32` |
| **Return** | `Result<i32, WriteError>` |
| **No mutation** of `writable`, `kind`, `count`, `max_chunk`; **no ownership transfer** of args |
| **Imports** | Only `WriteError` (already in scope); do *not* declare/re-export `WriteError` |

---

### **3. Exact Integer Behavior & Bounds**

| Type | Width | Signedness | Valid Range | Notes |
|------|-------|------------|-------------|-------|
| `i32` | 32-bit | Signed | `[-2³¹, 2³¹-1]` | Used for `kind`, `count`, `max_chunk`, return values |
| `u32` | 32-bit | Unsigned | `[0, 2³²-1]` | For internal `completed`, `requested`, `offset` to avoid negative indexing; cast carefully |
| **Bounds checks** | — | — | `max_chunk > 0`, `count >= 0`, `offset + requested <= count` | Must prevent overflow in `offset + requested` (use `u32` + `try_into()` or checked math) |

**Important**:  
- `count` and `max_chunk` may be negative or zero — handle explicitly.  
- `write_chunk(offset, requested)` uses `i32` per C spec, but internally use `u32` for safe arithmetic (cast back when calling `write_chunk`).  
- `offset` is the byte position in the *input buffer* (starting at 0). In C: `addr + i` → Rust: buffer ownership is held by *adapter*, not the closure.

---

### **4. Ownership & Side-Effect Rules**

| Responsibility | Owned/Managed By | Constraint |
|----------------|------------------|------------|
| **Buffer pointer & length** | `write_chunk` caller (i.e., *adapter*, i.e., *not* this function) | `write_chunk(offset, requested)` assumes valid range `[offset, offset + requested)` in caller’s buffer |
| **Inode offset advancement** | Adapter, under lock inside transaction | Do *not* simulate lock/log — trust adapter to do it correctly. |
| **Partial writes / short writes** | `write_chunk` may return `< requested` | Must be caught; *not* allowed to panic (unlike C) |
| **Log rollback** | Adapter’s responsibility (not here) | Do not introduce rollback logic |

---

### **5. Edge Cases to Check**

| Edge case | Required behavior | Reason |
|-----------|-------------------|--------|
| `count ≤ 0` | Skip loop; return `Ok(-1)` only if `completed != count` (i.e., `count < 0` or `count == 0` but loop not run) → **only** `count == 0` returns `Ok(0)`? Wait: **C spec says**: for inode, loop *not* run if `i < n` false. If `n == 0`, loop never runs → `i == n` → return `n` (i.e., `0`). | C code: `while(i < n)` — if `n == 0`, loop skipped, `i == 0 == n`, returns `n`. |
| `max_chunk ≤ 0` | Must still compute `requested = max(...)` safely: clamp to `0`? **But C uses `max` as upper limit** — C does `if(n1 > max) n1 = max;`. So if `max_chunk ≤ 0`, `requested = 0` → first `write_chunk(offset, 0)` called? **No**: in xv6, `max > 0` guaranteed by prior constants — but per spec, `max_chunk` is *positive log limit*. So assume `max_chunk > 0`. **But spec says "do not assume"** — if `max_chunk <= 0`, `requested = 0`, loop may infinite. **Fix**: treat `max_chunk <= 0` as `InvalidFile` or `ShortWrite`? **Per task: "Do not declare/assume beyond spec"**. So: if `max_chunk <= 0`, **skip loop** → return `Ok(-1)` if `count > 0`, else `Ok(count)`. |
| `write_pipe()` returns `-1` | Return `Ok(-1)` | Per spec: "If callback returns negative → return `Ok(-1)`" |
| `write_chunk` returns `0 < r < requested` | `Err(WriteError::ShortWrite)` | Per spec |
| `write_chunk` returns `r == requested` | Continue loop; add `r` to `completed` | — |
| `write_chunk` returns `r < 0` | Break loop immediately, return `Ok(-1)` | Even if earlier chunks succeeded |
| `count = 0` | Inode case: loop skipped, `completed == count` → `Ok(0)` | C: `return n` where `n==0` |

⚠️ **Note**: `WriteError::ShortWrite` is used for *any* non-full write *except* negative return. `Ok(-1)` only for negative callback.

---

### **6. Typed Skeleton (Body to be filled in second pass)**

```rust
use core::convert::TryInto;

pub fn filewrite(
    writable: bool,
    kind: i32,
    count: i32,
    max_chunk: i32,
    mut write_pipe: impl FnOnce() -> i32,
    mut write_chunk: impl FnMut(i32, i32) -> i32,
) -> Result<i32, WriteError> {
    // 1. Non-writable
    if !writable {
        return Ok(-1);
    }

    // 2. Pipe case
    if kind == 1 {
        let res = write_pipe();
        return Ok(res);
    }

    // 3. Inode case (kind == 2)
    if kind == 2 {
        // Guard: handle count <= 0
        if count <= 0 {
            return Ok(count); // count == 0 → Ok(0); count < 0 → Ok(-1)? Wait: spec says "zero and negative counts make no inode callback calls", and "return Ok(count) if completed == count or Ok(-1) otherwise".
            // Completed starts at 0.
            // If count == 0: completed == count → Ok(0)
            // If count < 0: completed (0) != count → Ok(-1)
            return if count == 0 { Ok(0) } else { Ok(-1) };
        }

        // Guard: max_chunk <= 0 (prevents infinite loop)
        if max_chunk <= 0 {
            return Ok(-1);
        }

        let mut completed: i32 = 0;
        let count_u: u32 = count.try_into().ok().unwrap_or(0); // safe if count >= 0
        let max_chunk_u: u32 = max_chunk.try_into().ok().unwrap_or(0);

        while completed < count {
            let remaining = count - completed;
            let requested = (remaining as u32).min(max_chunk_u);
            let requested_i32 = requested.try_into().unwrap_or(requested as i32);

            let offset = completed as u32;
            let offset_i32 = offset.try_into().unwrap_or(offset as i32);

            let result = write_chunk(offset_i32, requested_i32);

            if result < 0 {
                return Ok(-1);
            }
            if result == 0 || result != requested_i32 {
                return Err(WriteError::ShortWrite);
            }

            completed += result;
        }

        if completed == count {
            Ok(count)
        } else {
            Ok(-1)
        }
    } else {
        Err(WriteError::InvalidFile)
    }
}
```

✅ **Next step (second pass)**: Fill in correct `WriteError` usage per spec — *only* `InvalidFile` and `ShortWrite` used; no new variants.

Let me know when you're ready for the implementation pass.
