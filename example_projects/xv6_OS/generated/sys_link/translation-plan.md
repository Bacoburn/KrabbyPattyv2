**Translation Brief #1: `sys_link` — Control Flow & Contract Specification**

---

### **1. Overall Function Signature (Rust)**
```rust
pub fn sys_link<T>(
    is_directory: bool,
    reserve: impl FnOnce() -> T,
    insert: impl FnOnce(&T) -> bool,
    rollback: impl FnOnce(T),
) -> bool
```

- **`T`**: Opaque token type (opaque pointer/struct, owned, moved exactly once).
- **Return `bool`**:  
  `true` ⇔ success (link inserted);  
  `false` ⇔ failure (including directory case).

---

### **2. Control-Flow Steps (Strict Order Preserved)**

| Step | C Equivalent | Rust Responsibility | Key Constraints |
|------|--------------|---------------------|-----------------|
| **0** | `ip->type == T_DIR` check | `is_directory` pre-checked by caller (C side). If `true`, return `false` immediately — **no callbacks called**. | Must short-circuit *before* `reserve`/`insert`/`rollback`. |
| **1** | `ip->nlink++; iupdate(ip); iunlock(ip);` | Call `reserve()` — this **must** increment + persist source inode’s `nlink` under lock, then unlock. Returns `T`. | Must be called *only* if not directory. Must succeed unconditionally (no failure path to return early). |
| **2** | `nameiparent(new, name); ilock(dp); ...` | Call `insert(&token)` with a reference to the token returned by `reserve`. | `insert` is responsible for:<br>– resolving destination parent (`nameiparent` equivalent),<br>– locking it,<br>– checking device match,<br>– calling `dirlink`,<br>– unlocking parent. |
| **3a** | `return 0;` on success | If `insert` returns `true`, return `true`. **No rollback**. | Do *not* move or drop token here — ownership is *transferred* by `insert` (no need to retain). |
| **3b** | `goto bad;` on failure | If `insert` returns `false`, call `rollback(token)` *exactly once*, then return `false`. | `rollback` must: re-lock source, decrement `nlink`, persist, unlock. Must not be called if `insert` succeeded. |

---

### **3. Ownership & Lifetime Rules**

| Item | Rule |
|------|------|
| **Token `T`** | Owned by Rust; passed to `rollback` *only if* `insert` fails. **Never** copied or moved more than once. `reserve` returns it *moved-in* to `insert`; if `insert` fails, `rollback` consumes it. |
| **`reserve`** | Must be called **exactly once** if `!is_directory`. Must *not* fail — if underlying operation fails, panic (C uses `panic` on disk I/O failures). |
| **`insert`** | May fail (e.g., name collision, device mismatch, I/O error). Must return `true` on success, `false` on failure. |
| **`rollback`** | Must be called **exactly once** *iff* `insert` returns `false`. Must not be called otherwise. |
| **Error returns** | `false` is *always* returned on failure, including `is_directory` case. C returns `-1`; Rust returns `false` (bool-based success/fail abstraction). |

---

### **4. Edge Cases to Check (in Rust implementation)**

| Case | Action |
|------|--------|
| `is_directory == true` | Return `false` *immediately* — `reserve`, `insert`, `rollback` **must not be invoked**. |
| `reserve` panics (e.g., disk I/O error) | Propagate panic (C does `panic("...")` on I/O failure). |
| `insert` panics | Same — C panics on `readi/writei` failure. |
| `insert` returns `false` but `rollback` panics | Propagate panic — but contract *assumes* `rollback` is infallible (C uses `iunlockput`, which cannot fail). |
| Token dropped without being used (e.g., if `reserve` succeeds but `insert` is not called) | Should not happen — `reserve` is only called if `!is_directory`, and `insert` *always* runs afterward unless `is_directory`. |
| Token used twice (e.g., moved into both `insert` and `rollback`) | Prevented by ownership: `reserve` returns `T` by value, `insert` takes `&T`, `rollback` takes `T` *by value* — compiler enforces move-once. |

---

### **5. Responsibility Boundary**

| Layer | Responsible For |
|-------|-----------------|
| **Rust (`sys_link` function)** | • Control-flow orchestration<br>• Ensuring `reserve` → `insert` → (optional) `rollback` order<br>• Avoiding double-calls of `rollback`<br>• Early exit on `is_directory` |
| **Caller (C adapter / kernel)** | • Locking source inode *before* `is_directory` check (C’s `ilock(ip)` precedes directory check)<br>• Argument parsing (`namei`, `nameiparent`) — *not* in scope of `sys_link` Rust function<br>• Transaction management (`begin_op`, `end_op`) — handled outside this function<br>• Reference counting (`iput`, `iget`) — handled outside |

> 🔔 **Note**: The Rust `sys_link` is *not* responsible for I/O or locking — it *depends* on callbacks (`reserve`, `insert`, `rollback`) to implement those. It only enforces the *semantics* and *order* required by the xv6 transactional link protocol.

---

### **6. Typed Skeleton (Rust, body left for Pass #2)**

```rust
pub fn sys_link<T>(
    is_directory: bool,
    reserve: impl FnOnce() -> T,
    insert: impl FnOnce(&T) -> bool,
    rollback: impl FnOnce(T),
) -> bool {
    // TODO: Check directory case — return false early if is_directory
    // TODO: Call reserve, capture token
    // TODO: Call insert with &token
    // TODO: On success, return true
    // TODO: On failure, call rollback(token) and return false
}
```

---

Let me know when you’re ready for the second pass: I’ll fill in the body with safe Rust semantics matching this contract.
