**Translation Brief: `exit` Function — C-to-Rust Conversion**

1. **Purpose & Contract**  
   Translate a kernel-level `exit` function from xv6 C to a pure, bounded Rust function.  
   This function operates on *one* process-table entry (i.e., it’s *not* the full `exit()` syscall handler—just the per-process logic).  
   It returns `(reparent: bool, wake_init: bool)` indicating which actions must be taken by the *caller* (e.g., in the process-table lock holder’s context).  
   **No state mutation or locking is done inside this function**; all side effects are described via the return tuple.

2. **C Behavior to Preserve**  
   In the xv6 kernel (`kproc.c` / `sysproc.c`):
   - If `is_child` (i.e., current process is a child), the kernel *must* reparent it to `initproc`.
   - If `is_child && zombie` (i.e., current process is a child and is already marked zombie), the kernel *must* wake up `initproc` (which is waiting for children to exit).
   - The process-table entry is *already locked* (by the caller); this function only computes what to do *next* for *this* entry.
   - Order matters: reparenting is unconditional for children; `wake_init` is conditional on both flags.

3. **Rust Signature & Safety Constraints**
   ```rust
   pub fn exit(is_child: bool, zombie: bool) -> (bool, bool);
   ```
   - **Input types**: `bool` (std::bool, 1 byte, `true`/`false` only).  
   - **Return type**: `(bool, bool)` — a pair of booleans.
   - **No `unsafe`** used here — purely safe logic.  
   - **No allocation, no I/O, no side effects**. Pure function.
   - **Bounds**: None (booleans are always in range).
   - **Ownership**: Inputs borrowed by value (copied); return owned pair.

4. **Behavior Mapping Table**
   | `is_child` | `zombie` | `reparent` | `wake_init` | Rationale |
   |------------|----------|------------|-------------|-----------|
   | `false`    | `false`  | `false`    | `false`     | Not a child → nothing to reparent or wake |
   | `false`    | `true`   | `false`    | `false`     | Not a child (e.g., kernel thread?) → no reparent/wake |
   | `true`     | `false`  | `true`     | `false`     | Child but not yet zombie → reparent only |
   | `true`     | `true`   | `true`     | `true`      | Child & zombie → reparent *and* wake init |

5. **Edge Cases to Verify in Implementation**
   - `is_child == true` *must* imply `reparent == true` (no exceptions).
   - `wake_init` is `true` *iff* `is_child && zombie`.
   - The function must not depend on global state (e.g., no access to `initproc` pointer).  
     *(That’s the adapter’s job: interpret `(true, true)` as “reparent to &mut initproc and call wake(&mut initproc).”)*

6. **Adapter Responsibilities (outside this function)**
   - Acquire/release the process-table lock (outside this function).
   - When `reparent == true`, perform actual reparenting (e.g., `p->parent = initproc`).
   - When `wake_init == true`, call `wakeup(&initproc)` or equivalent.
   - After this call, mark the process as zombie (if needed).
   - Validate input invariants (e.g., `is_child && !zombie` is valid — a child can be exiting before `wait` is called).

7. **Typed Skeleton (Body Left Blank)**
   ```rust
   /// Computes reparenting and init-wake actions for a process exiting.
   /// Must be called while holding the process-table lock.
   ///
   /// Returns `(reparent, wake_init)` — flags telling the caller what to do next.
   pub fn exit(is_child: bool, zombie: bool) -> (bool, bool) {
       // TODO: Implement per spec (pure boolean logic)
       unimplemented!("exit logic: compute reparent/wake_init based on is_child and zombie")
   }
   ```

**Next Step**: In a second request, fill the body of `exit` using the truth table above — only pure logic, no external state or unsafe code.
