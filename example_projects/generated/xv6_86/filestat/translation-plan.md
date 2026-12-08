**Translation Brief #1: `filestat` Function**

1. **Function Signature & Visibility**  
   - Rust: `pub fn filestat(f: &mut File, st: &mut Stat) -> i32`  
   - **Note**: The C signature is `int filestat(struct file *f, struct stat *st)`. Rust must preserve pointer semantics: `f` and `st` are mutable references (mutable because `st` is written; `f` may be used mutably in future extensions, but here only for field access—immutable would suffice, but C uses non-const; align to C’s non-const for safety and compatibility).  
   - Return type: `i32` (match C `int`, i.e., signed 32-bit).

2. **Input Contracts & Invariants (from C behavior)**  
   - `f` is a valid pointer to a `struct file` (non-null; caller ensures lifetime).  
   - `st` is a valid pointer to an uninitialized or previously valid `struct stat` (caller ensures non-null).  
   - `f->type` is one of the known constants (C constants: `FD_NONE = 0`, `FD_PIPE = 1`, `FD_INODE = 2`).  
   - `f->ip` is a pointer to a valid `struct inode` *only if* `f->type == FD_INODE`; otherwise it may be garbage or null, but must **not be dereferenced** in false path.

3. **C Semantics to Preserve**  
   - **Branch logic**:  
     - If `f.type == FD_INODE (2)`:  
       - Lock the inode (`ilock(f->ip)`),  
       - Call `stati(f->ip, st)` (writes `*st`),  
       - Unlock inode (`iunlock(f->ip)`),  
       - Return `0`.  
     - Else:  
       - **Skip all inode access**, return `-1`.  
   - **No side effects in false path**: absolutely no locking, no `stati`, no write to `*st`.  
   - **Atomicity of inode operations**: `ilock`/`iunlock` bracket `stati`; this ordering must be preserved.

4. **Rust Integer Types & Widths**  
   - `i32` for `kind` (per prompt), but here used for `f->type` as well—so `File.type` is `i32`.  
   - `i32` return type (`0` or `-1`).  
   - `st` points to `Stat` (defined elsewhere; assumed POD, no destructors needed).  
   - `f->ip` is a pointer to `Inode`; for now treat as opaque pointer (e.g., `*mut Inode`), but locking primitives will be provided by adapter.

5. **Bounds & Ownership Rules**  
   - No heap allocation or deallocation in `filestat`.  
   - `&mut File` and `&mut Stat` imply exclusive access during call (Rust enforces).  
   - **No ownership transfer**: `f.ip` is not moved; only dereferenced for locking/writing `st`.  
   - `Inode` is externally managed (by kernel); Rust code must not drop/free it.

6. **Edge Cases to Check (Guardian Responsibility)**  
   - ✅ `f.type != FD_INODE`: short-circuit immediately — do **not** access `f.ip` or `st`.  
   - ✅ `f.ip` must be non-null **only if** `f.type == FD_INODE`. In the true path, `ilock` likely asserts non-null, but caller guarantees this.  
   - ❌ *Do not assume* `f.ip != null` when `f.type != FD_INODE`; the false branch must be side-effect-free even if `f.ip` is dangling.  
   - ⚠️ `st` contents before call are irrelevant; it is *overwritten* only in true path.

7. **Adapter Responsibilities (Kernel Runtime)**  
   - Provide:  
     - `ilock(ip: *mut Inode)` and `iunlock(ip: *mut Inode)` (safe wrappers allowed, but must match C memory safety).  
     - `stati(ip: *mut Inode, st: *mut Stat)` — may mutate `st`.  
     - `FD_NONE`, `FD_PIPE`, `FD_INODE` constants (as `i32` or cast to it).  
     - `struct File { type: i32, ip: *mut Inode, ... }` and `struct Stat { ... }` FFI-compatible with C.

8. **Generated Function Responsibilities**  
   - Only perform:  
     - Load `f.type`,  
     - Compare to `FD_INODE`,  
     - Conditional execution (branch or `if`),  
     - In true path:  
       - Call `ilock`,  
       - Call `stati`,  
       - Call `iunlock`,  
       - Return `0`.  
     - In false path: return `-1`.  
   - Do **not** add extra checks (e.g., null checks on `f.ip`) unless the C code had them — xv6 does *not* null-check before `ilock`; assumes caller correctness.

9. **Typed Skeleton (Rust)**  
   ```rust
   // Constants (provided by adapter or inline):
   // const FD_NONE: i32 = 0;
   // const FD_PIPE: i32 = 1;
   // const FD_INODE: i32 = 2;

   pub fn filestat(f: &mut File, st: &mut Stat) -> i32 {
       // TODO: load f.type
       // TODO: compare to FD_INODE
       // TODO: if true: ilock, stati, iunlock, return 0
       // TODO: else: return -1
   }
   ```

10. **Final Notes**  
    - No panics should occur in `filestat`; failures are signalled via return code.  
    - `st` is written **only once** in the true path (by `stati`).  
    - Preserve C *exact* return values: `0` on success, `-1` otherwise.  
    - Do *not* use `Result`; C ABI requires raw `i32`.  

Ready for second pass to fill in `TODO` with safe Rust control flow and FFI bindings.
