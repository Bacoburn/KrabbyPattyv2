**Translation Brief #1: `bzero` Control-Flow & Contract**

**Purpose**: Translate the xv6 kernel’s `bzero` C function (operating on a locked block buffer) into a safe, minimal Rust abstraction that preserves *observable behavior* while abstracting low-level memory management behind an adapter-provided token-passing interface.

**Reference C Behavior** (xv6-style):
```c
void bzero(struct buf *bp) {
    struct superblock *sb = &sb;
    // bp->b_data is a locked block buffer (e.g., page-aligned, refcounted, pinned)
    memset(bp->b_data, 0, BSIZE);  // BSIZE = 512 or 4096, but *exact size is adapter-configured*
    // Log the zeroed block for recovery/tracing (e.g., journal write-ahead)
    log_write(bp);
    // Release the buffer (decrement refcount, unlock, maybe put on freelist)
    brelse(bp);
}
```
- `bp` is obtained externally (e.g., `bread`), locked, and pinned.
- `memset` zeros `BSIZE` bytes (implementation-defined, but *fixed per kernel build*).
- Logging and release must happen *exactly once*, *in order*, *even on panic* (in real xv6, not panic-recovery—just sequential correctness).

---

### ✅ Rust Contract (Per Requirement)

```rust
pub fn bzero<T: Copy>(
    load: impl FnOnce() -> T,
    clear: impl FnOnce(T),
    log: impl FnOnce(T),
    release: impl FnOnce(T),
)
```

#### Step-by-Step Control-Flow:

1. **Load Phase**  
   - `load()` is called **exactly once**.  
   - Returns an opaque token `T: Copy` (e.g., `NonNull<c_void>`, `Arc<Buf>`, or `Rc<BufLock>`—*ownership transfer semantics handled by adapter*).  
   - `T` *must* represent a valid, locked, zeroable block buffer state.

2. **Clear Phase**  
   - `clear(token)` called **once**, with the token from `load()`.  
   - *Implementation responsibility*: Zero all bytes in the underlying buffer (size `BSIZE`, known to adapter).  
   - **Must not fail** (no `Result`—`bzero` is infallible in xv6).  
   - If failure occurs, it’s a *kernel panic* (handled by adapter or runtime, *not* the function).

3. **Log Phase**  
   - `log(token)` called **once**, with the *same* token.  
   - *Adapter responsibility*: Serialize the *pre-zeroed* content? → **NO** — xv6 logs the *zeroed* buffer’s metadata (e.g., block number + “written as zero”).  
   - Ensure `log` does *not* reuse/copy `token` beyond the call (it must be consumed by reference or move—but signature mandates `FnOnce`, so move is guaranteed).

4. **Release Phase**  
   - `release(token)` called **once**, with the *same* token.  
   - *Adapter responsibility*: Unlock, decrement refcount, and possibly return buffer to freelist.  
   - Must *not* be called before `clear`/`log`. Order is enforced by control flow.

---

### 🔒 Ownership, Bounds & Safety Rules

| Rule | Description |
|------|-------------|
| **Token Type `T`** | Must be `Copy` (so it can be passed to 3 functions *by value* without moves). |
| **Noalias** | `load` must return a token referencing *distinct* storage (no aliasing with prior buffers). |
| **Zeroing Size** | `clear` must zero exactly `BSIZE` bytes (size provided by adapter at runtime or compile-time const; *not* encoded in signature). |
| **No Early Exit** | All four functions *must* be called, in order. Panic on error (adapter’s responsibility). |
| **No Dangling** | Token must remain valid through `clear`, `log`, `release`. Adapter must ensure lifetime safety. |
| **Idempotency** | Calling `bzero` twice on *same buffer* requires *two* `load()` calls (not deduped). |

---

### 🧩 Responsibilities Split

| Responsibility | Handled by **Adapter** | Handled by **Generated `bzero` body** |
|----------------|------------------------|----------------------------------------|
| Token creation (`load`) | ✅ (e.g., alloc + lock buffer) | ❌ |
| Zeroing buffer (`clear`) | ✅ (uses `core::ptr::write_bytes`) | ❌ (body must invoke `clear(token)` with correct size) |
| Logging metadata (`log`) | ✅ (e.g., `log_write` to journal) | ❌ |
| Release (`release`) | ✅ (e.g., `brelse`) | ❌ |
| Size `BSIZE` awareness | ✅ (via `clear` signature or environment) | ❌ (body must ensure `clear` receives correct size) |
| Order enforcement | ✅ (via control flow) | ✅ (only one path: load → clear → log → release) |

---

### 📜 Typed Skeleton (For Second Pass)

```rust
use core::ptr;

pub fn bzero<T: Copy>(
    load: impl FnOnce() -> T,
    clear: impl FnOnce(T),
    log: impl FnOnce(T),
    release: impl FnOnce(T),
) {
    // 1. Acquire token
    let token = load();

    // 2. Zero the underlying buffer (BSIZE bytes)
    //    ⚠️ Adapter must ensure `token` points to a 1-page buffer of size `BSIZE`
    //    Implementation: call `clear(token)` with `token` and `BSIZE` known to adapter
    clear(token); // ← *body must not modify token; just pass it*

    // 3. Log the cleared buffer
    log(token);

    // 4. Release the buffer
    release(token);
}
```

> **Note for Next Pass**: Fill in how `clear` gets `BSIZE` (e.g., via closure capture, or trait-based abstraction). Prefer: `clear: impl FnOnce(T, usize)` — but **contract forbids change**. So: adapter *must* close over `BSIZE` in `clear`. Do not add extra params.

---

✅ Ready for second request (implementation fleshing).
