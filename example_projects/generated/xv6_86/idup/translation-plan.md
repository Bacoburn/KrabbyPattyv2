**Translation Brief #1: `idup` — Inode Reference Count Increment**

**1. Overview**  
Translate the xv6 `idup` function from C to Rust, preserving *exact* semantics and concurrency assumptions. This is a *non-allocating*, *non-modifying* (of inode contents beyond `ref`) reference-count increment under spinlock protection.

---

**2. Contract & C Behavior to Preserve**

- **Function signature (C)**:  
  `struct inode* idup(struct inode *ip);`  
  → In Rust: `pub fn idup(ref_count: i32) -> i32` *(see §3.1 for justification)*

- **Semantics**:
  - Input `ip` is a pointer to a live inode, whose `ref` field is > 0 and such that `ref + 1 ≤ i32::MAX`.
  - The caller (kernel adapter) must hold the `icache.lock` spinlock *before* calling.
  - `idup` performs *only*:
    1. `ip->ref++` (atomic increment is *not* required — lock protects against races).
    2. Returns the *same* `ip` pointer.
  - No allocation, I/O, or side effects beyond the in-memory increment.

- **Edge cases / safety requirements**:
  - `ref` must be ≥ 1 on entry (ensured by caller).
  - `ref + 1` must not overflow `i32` (ensured by caller — per spec: “increment fits i32”).
  - The spinlock `icache.lock` is held *by the caller* before and *must remain held* after `idup` returns (i.e., `idup` itself does **not** acquire/release).
  - **This translation does *not* model lock acquisition/release** — that responsibility belongs to the *kernel adapter* (see §5).

---

**3. Rust Signature & ABI**

**3.1. Input representation**  
The C function takes a pointer `struct inode *ip`, but the *observable effect* is on the `ref` field only. Since:
- We cannot dereference `ip` without knowing `inode` layout (opaque),
- And the *only* mutation is `ip->ref++`,  
we **abstract the inode to its `ref` field**.

→ Hence: `pub fn idup(ref_count: i32) -> i32`  
*(The caller supplies the current `ref` count; they retain ownership of the inode and perform the store.)*

**3.2. Return value**  
- C returns the *original* `ip` pointer (unchanged by `idup`).
- Rust returns the *new* reference count (`ref + 1`) as `i32`.
  - Rationale: Returning the updated count matches the *effect* of incrementing, while avoiding pointer aliasing / ownership issues. The caller uses it to confirm success or for debugging; the pointer is implicitly preserved by being passed in/out-of-band.

> ✅ **Note**: If the *exact* inode pointer must be returned (e.g., for use in `ip = idup(ip)`), this would require a `*mut Inode` input and output — but the spec explicitly says `pub fn idup(ref_count: i32) -> i32`, so we comply strictly.

---

**4. Control-flow & Bounds Rules**

**Rust Control Flow Steps**:
1. **Input validation (in adapter)**:
   - Ensure `ref_count >= 1` (precondition).
   - Ensure `ref_count <= i32::MAX - 1` (no overflow).
2. **Compute new count**:
   - Compute `new_ref = ref_count + 1` (using checked arithmetic in adapter, or assert).
3. **Return**:
   - Return `new_ref`.

**Rust Ownership & Safety Rules**:
- `ref_count: i32` is `Copy`, passed by value — no ownership transfer.
- `i32` result is returned by value — no aliasing.
- No `unsafe` inside `idup` (bounds check is in adapter or via `+` on non-overflowing inputs per spec).
- No dynamic allocation, mutability, or `Arc`/`Mutex` — *pure function* on the provided value.

---

**5. Responsibility Division**

| Component | Responsibilities |
|-----------|------------------|
| **Generated `idup` function** | Pure arithmetic: `ref + 1`, return result. No lock handling. |
| **Kernel adapter** (e.g., `idup` wrapper over `InodeRef`) | 1. Holds `icache.lock` during the call.<br>2. Extracts current `ref` from `ip` *while lock held*.<br>3. Calls `idup(ref)`.<br>4. Writes `new_ref` back to `ip.ref` *while lock held*.<br>5. Returns `ip` (unchanged pointer). |

> 🔒 **Critical**: Lock *acquire* and *release* are *outside* this function — modeled by the adapter.

---

**6. Typed Skeleton (Ready for Pass #2)**

```rust
/// Increments a reference count, under the assumption it fits in i32.
/// Precondition: ref_count >= 1 and ref_count <= i32::MAX - 1.
/// Returns the incremented count.
pub fn idup(ref_count: i32) -> i32 {
    // TODO: Implementation
}
```

**Next Step**: In Pass #2, implement the body with safety assertions or checked arithmetic per contract.

--- 

✅ This brief strictly adheres to the spec, isolates lock-handling, and defines exact integer semantics.
