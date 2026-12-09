**Translation Brief #1: `kalloc` — From xv6 C to Rust**

1. **Purpose & Contract**  
   - Translate the xv6 kernel’s `kalloc()` function (from `kalloc.c`) into a safe Rust wrapper that *does not* assume ownership of the free list itself, but *does* safely extract a node from it.  
   - The Rust function must not allocate memory, call `malloc`, or assume heap layout; it only manipulates the provided `head` and uses the `next` closure to inspect the list’s successor field (as stored in the node’s first word, i.e., the “next” pointer).  
   - The function must preserve the exact semantics of the C `kalloc()` when called under the kernel lock:  
     - If the free list is empty (`head == NULL`), return `None`.  
     - If the free list is non-empty, return `Some((page, next_page))` where `next_page` is the *immediate* successor as per the `next` closure — even if `next_page` is `NULL` (i.e., `None`).  
     - Must call `next(page)` *exactly once* per non-empty invocation; never call it when `head.is_none()`.

2. **Signature & Generics**  
   ```rust
   pub fn kalloc<T: Copy>(
       head: Option<T>,
       next: impl FnOnce(T) -> Option<T>,
   ) -> Option<(T, Option<T>)>
   ```
   - `T`: Opaque handle type (e.g., `usize`, `*mut T`, or a wrapper struct), but **must** be `Copy` because nodes are duplicated for return and no move semantics apply.  
   - `next`: A *one-shot* callback that, given a node `T`, returns its successor (as stored in the first field). It corresponds to `((char*)page + 0)` in C (i.e., dereferencing the first word of the page).  
   - Return type encodes `(extracted_node, successor)`. The caller (kernel adapter) is responsible for updating the head pointer *after* this call.

3. **C Behavior to Preserve (xv6 `kalloc()`)**  
   ```c
   char*
   kalloc(void)
   {
     struct run *r;
     if ((r = runhead) == 0)
       return 0;
     runhead = r->next;
     return (char*)r;
   }
   ```
   - `runhead` is `head` → `Option<T>`.  
   - `r->next` is computed via `next(r)` → `impl FnOnce(T) -> Option<T>`.  
   - `return (char*)r` → `Some((r, next(r)))`.  
   - No side effects beyond reading `r->next`; *no mutation* of `runhead` in this function — mutation is the adapter’s responsibility.

4. **Edge Cases & Bounds/Ownership Rules**  
   - **Empty list (`head = None`)**:  
     - Do *not* invoke `next`. Return `None`.  
   - **Single-node list (`head = Some(p)`, `next(p) = None`)**:  
     - Call `next(p)` once, return `Some((p, None))`.  
   - **Non-empty list**:  
     - Call `next(p)` exactly once. Return `Some((p, Some(s)))`.  
   - **Safety**:  
     - `T: Copy` ensures no move or drop semantics interfere with raw-pointer-like behavior.  
     - `head` is consumed by value; no aliasing or re-use allowed.  
     - `next` is `FnOnce`, so it may capture mutable state (e.g., to read from a shared `runhead` field behind a lock).  
   - **No panics**: If `next(p)` returns `Some(_)`, it must be a valid successor (as the adapter guarantees consistency under lock). The Rust code should *not* add new checks (e.g., null dereference) — the adapter ensures `next` is safe.

5. **Responsibilities**  
   - **Generated `kalloc` function**:  
     - Implement the logic of inspecting `head` and returning `(node, next)` per semantics.  
     - Ensure `next` is called *at most once*, only when `head.is_some()`.  
     - Return `Option<(T, Option<T>)>` exactly as specified.  
   - **Kernel adapter (external to this function)**:  
     - Holds the allocator lock (e.g., `spinlock_t`) across `kalloc` calls.  
     - Provides `head` as a *snapshot* (e.g., reads `runhead` under lock, passes to `kalloc`).  
     - After `kalloc` returns `Some((page, succ))`, updates the list head to `succ` (if desired) and manages `page`’s lifetime.  
     - May convert `T` to/from raw pointers (e.g., `T = *mut T` or `T = usize`).

6. **Typed Skeleton (Body Left for Second Pass)**  
   ```rust
   pub fn kalloc<T: Copy>(
       head: Option<T>,
       next: impl FnOnce(T) -> Option<T>,
   ) -> Option<(T, Option<T>)> {
       // TODO: implement logic per the contract:
       // - return None if head.is_none()
       // - otherwise, extract and return Some((page, successor))
   }
   ```

**Note for Second Pass**: Implement the skeleton by handling the `Option` pattern explicitly, ensuring `next` is called exactly once and never on `None`. The implementation should be a pure, non-panicking match on `head`.
