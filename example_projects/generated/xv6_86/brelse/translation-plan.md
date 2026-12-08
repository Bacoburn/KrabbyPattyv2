**Translation Brief for `brelse` — C-to-Rust Kernel Function**

**1. Purpose & Contract**  
Translate the xv6 `brelse` function (buffer release) into a pure Rust function with *explicit control-flow splitting*:  
- The **callee** (Rust `brelse`) performs *only* the reference-count decrement and the conditional list-movement *precondition check*.  
- The **caller/adapter** (in Rust or via FFI glue) is responsible for:  
  - Ensuring the sleep lock is held *before* calling (and releasing it *inside* the C caller — but in Rust we assume the lock is already released before entry, per spec).  
  - Holding the `bcache.lock` (spinlock) when the buffer is moved to the MRU end.  
  - Managing `bcache.head`, `bcache.lock`, and the doubly-linked buffer list.

**2. Input / Output Signature**  
`pub fn brelse(ref_count: u32) -> (u32, bool)`  
- `ref_count`: Current reference count (`b->refcnt`), **after** the sleep lock release but **before** the spinlock acquire in C.  
- **Return**:  
  - `u32`: `ref_count.wrapping_sub(1)` — the new ref count (i.e., `ref_count - 1`, wrapping on underflow like C `u32--`).  
  - `bool`: `true` **iff** the new ref count is `0` (i.e., buffer is now unreferenced and *must* be moved to MRU list).  

**3. C Behavior to Preserve**  
- `b->refcnt--` is done atomically *conceptually* (but in practice non-atomic due to spinlock protection *before* decrement), but in our Rust translation, the decrement is *fully local* and *not concurrency-safe* — concurrency is guaranteed by caller’s locking discipline.  
- Decrement is unsigned arithmetic: `ref_count - 1` with wrap-around (though in correct xv6 usage, `refcnt` never underflows because lock protocol prevents double-release).  
- When `refcnt == 0` *after* decrement:  
  - Buffer is removed from its current list position (via `next`/`prev` pointer surgery).  
  - Inserted at the head of the LRU list (i.e., most-recently-used end).  
- **This surgery is *not* done by `brelse` in Rust** — it is delegated to the *adapter* when the boolean is `true`.

**4. Bounds & Safety Guarantees**  
- `ref_count` is assumed non-zero before call (violation would be a bug in caller; Rust does *not* panic on underflow — use `.wrapping_sub(1)` per spec).  
- No panics required in `brelse` itself (C `panic` is for precondition violations — we assume *caller* guarantees correctness).  
- Return values are *always* well-defined; no `Option` or `Result` needed.

**5. Ownership & Responsibility Split**  
| Step | Handled by `brelse` (this function) | Handled by Adapter (caller / kernel glue) |
|------|--------------------------------------|-------------------------------------------|
| Lock acquisition/release (`bcache.lock`) | ❌ No lock operations | ✅ Must hold `bcache.lock` *before* moving the buffer when boolean is `true` |
| Buffer list surgery (`next`/`prev` pointers) | ❌ Returns signal (`bool`) | ✅ Executes pointer rewiring only when `true` |
| Sleep lock check/release | ❌ *Not* in this function (assumed done in caller) | ✅ Already done by caller before calling `brelse` |
| Decrement & conditional test | ✅ Only arithmetic & logic | — |

**6. Edge Cases & Assumptions**  
- If `ref_count == 0` *before* call → result is `(u32::MAX, false)` — but this is a caller bug (double-release); Rust does not guard.  
- `ref_count == 1` → result `(0, true)`.  
- `ref_count > 1` → result `(n-1, false)`.  
- No `&mut buf` pointer involved: pointer logic is abstracted away; only the scalar `refcnt` is passed in.  
- No data races: the caller ensures `bcache.lock` is held during the MRU list update *if* `bool == true`.

---

### Typed Skeleton (to be filled in second pass)

```rust
/// Returns (new_ref_count, should_move_to_mru)
pub fn brelse(ref_count: u32) -> (u32, bool) {
    // TODO: Perform the decrement and comparison.
    // - Use `wrapping_sub(1)` to match C unsigned arithmetic.
    // - Return `(new_count, new_count == 0)`.
}
```
