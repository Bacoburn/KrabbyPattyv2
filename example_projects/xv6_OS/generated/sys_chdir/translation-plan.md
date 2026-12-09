**Translation Brief #1: `sys_chdir`**

1. **C Source Contract (Reference)**  
   - Expected signature: `int sys_chdir(void)` in the xv6 kernel (x86).  
   - However, the *contracted* Rust variant is:  
     `pub fn sys_chdir(kind: i16) -> bool`  
   - Behavior: returns `true` **iff** `kind == 1`.  
   - All other logic (path resolution, inode locking, directory changes, etc.) is delegated to the *kernel adapter*, which is outside the scope of this function.

2. **Control-Flow Steps**  
   1. Receive `kind: i16`.  
   2. Compare `kind` against the constant `1` (literal `i16::from(1)` or `1_i16`).  
   3. Return `true` if equal; otherwise `false`.  
   No branching beyond the single comparison is required.

3. **Rust Signature & Types**  
   - Function: `pub fn sys_chdir(kind: i16) -> bool`  
   - Argument `kind`: signed 16-bit integer (C `short`), value is *already validated* by the adapter (e.g., comes from an inode field or system call dispatch).  
   - Return type: `bool` (Rust `bool`, i.e., `u1` in LLVM; `true`/`false`).  
   - *No* `unsafe`, *no* imports, *no* `extern`, *no* pointers.

4. **Bounds & Ownership Rules**  
   - `kind` is a simple value type—no lifetimes, references, or ownership semantics.  
   - No heap or stack allocations; no mutation of state.  
   - Entire function is *pure* and *idempotent*.

5. **C Behavior to Preserve**  
   - In the original xv6, `sys_chdir` updates the current working directory; but per contract, *only the boolean result* is exposed here.  
   - The `kind == 1` condition corresponds to “change dir succeeded” (e.g., the inode type is `T_DIR`).  
   - Assume the adapter ensures `kind` is in range for the inode type enum (e.g., 0 = `T_FILE`, 1 = `T_DIR`, etc.), but the function itself does *not* validate that.

6. **Edge Cases to Check (in adapter, not in function)**  
   - `kind` may be negative or > `1`, but the function only checks equality to `1`.  
   - Overflow/underflow not applicable (no arithmetic).  
   - Null/invalid pointers irrelevant — no pointers involved.

7. **Responsibility Separation**  
   - ✅ *Rust function*:  
     - Compare `kind` to `1_i16`.  
     - Return `true`/`false`.  
   - ❌ *Not part of this function*:  
     - Inode access, path parsing, lock acquisition, transaction handling, working directory update — all handled by the **kernel adapter**.

---

**Typed Skeleton (to be filled in second pass):**

```rust
pub fn sys_chdir(kind: i16) -> bool {
    // TODO: Implement as per brief — single comparison.
}
```
