**Translation Brief #1: `ideintr` Control-Flow Specification**

1. **Function Signature (Rust)**  
   ```rust
   pub fn ideintr<T: Copy>(
       request: Option<(T, bool)>,
       ready: impl FnOnce() -> bool,
       read: impl FnOnce(T),
       finish: impl FnOnce(T),
       start_next: impl FnOnce(),
   )
   ```
   - `T`: Generic token type, *must* implement `Copy` (to permit reuse after move).
   - Parameters are all consumed by value; function is `pub` and side-effecting only via callbacks.

2. **Input Semantics (C → Rust)**  
   - `request: Option<(T, bool)>` corresponds to C’s `struct ide_request *req` where:
     - `req == NULL` ↔ `None`
     - `req != NULL` ↔ `Some((token, dirty))`
     - `dirty` bit (`bool`) corresponds to `req->dirty` (1 = buffer was written to, 0 = clean read).
   - **No mutation of `request` by callee**; ownership passes entirely to `ideintr`.

3. **Control-Flow Steps**  
   Numbered steps below must be *exactly* preserved:
   1. **Early exit** if `request.is_none()`:  
      - Return *immediately* without calling any callback.
   2. **Extract components**:  
      - `let (token, dirty) = request.unwrap();`
   3. **Branch on `dirty`**:
      - **Case A (`dirty == false`)**:
         1. Call `ready()`.
         2. If `ready()` returns `true`, call `read(token)`.
         3. *(If `ready()` returns `false`, `read` is skipped.)*
      - **Case B (`dirty == true`)**:
         1. Skip `ready()` and `read()` entirely.
   4. **Always call `finish(token)`**, regardless of `dirty` or `ready()` result.
   5. **Finally**, call `start_next()`.

4. **Callback Semantics & Guarantees**
   - `ready()`:
     - Returns `bool`: `true` ⇒ proceed to `read`, `false` ⇒ skip `read`.
     - Must be called *at most once* (and only if `dirty == false`).
   - `read(token)`:
     - Called *at most once* (only if `dirty == false && ready() == true`).
     - Token is passed *by value*; `T: Copy` ensures safe duplication (C: token is pointer/struct copied).
   - `finish(token)`:
     - Called *exactly once* if `request.is_some()`.
     - Semantically: “C marks buffer valid, clears dirty, wakes waiter”.
   - `start_next()`:
     - Called *exactly once* after `finish()` if `request.is_some()`.
     - Semantically: “C starts next request and releases lock”.

5. **Edge Cases & Safety Rules**
   - ✅ `request == None` ⇒ no callbacks executed.
   - ✅ `dirty == true` ⇒ `ready()` and `read()` *not* invoked.
   - ✅ `dirty == false && ready() == false` ⇒ `read()` *not* invoked, but `finish()` *is*.
   - ✅ `finish()` and `start_next()` are *always* called in order if `request.is_some()`.
   - ❌ No callback shall be called more than once (enforced by `FnOnce`).
   - ❌ `token` must not be used after `read`/`finish`, but `Copy` ensures safe passing to both.

6. **Responsibility Boundaries**
   - **C adapter (caller)**:
     - Ensures `request` is popped from queue *before* call.
     - Holds IDE lock across call (handled externally).
     - Must *not* hold buffer state after `finish` (per contract).
   - **Generated `ideintr` function**:
     - Implements *only* the control flow above.
     - No buffer manipulation, no locking, no queue operations — only callback orchestration.

7. **Typed Skeleton (Body Omitted)**  
   ```rust
   pub fn ideintr<T: Copy>(
       request: Option<(T, bool)>,
       ready: impl FnOnce() -> bool,
       read: impl FnOnce(T),
       finish: impl FnOnce(T),
       start_next: impl FnOnce(),
   ) {
       // Implementation body omitted — per instructions
   }
   ```  

Ready for second-pass implementation.
