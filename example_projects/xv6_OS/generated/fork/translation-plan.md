**Translation Brief #1: `fork` Function (xv6-style)**

1. **Function Signature (Rust)**  
   ```rust
   pub fn fork(allocate: impl FnOnce() -> bool, copy_memory: impl FnOnce() -> bool) -> bool
   ```

2. **Control-flow Steps**  
   - **Step 1**: Invoke `allocate()`.  
     - *C behavior preserved*: This corresponds to allocating resources for the new child process (e.g., `kalloc` of `proc` struct, page table setup, etc.).  
     - *Rust semantics*: A one-shot closure returning `bool`, `true` on success, `false` on failure (no panic allowed—failure must be recoverable).  
   - **Step 2**: If `allocate()` returns `false`, **do not** call `copy_memory()` and immediately return `false`.  
     - *Rust safety*: No resource leak; no cleanup needed in Rust layer (C side is responsible for cleanup on failure).  
   - **Step 3**: Otherwise, invoke `copy_memory()` exactly once.  
     - *C behavior preserved*: Copies parent’s memory (e.g., `copyuvm`), including page table entries, COW marks, etc. May fail (e.g., OOM) and *must* return `false`; in that case, C side must clean up (e.g., deallocate child `proc`, drop page table).  
   - **Step 4**: Return the `bool` result of `copy_memory()`.  
     - `true` → child created successfully (C now owns child, parent returns child PID, child returns 0);  
     - `false` → fork failed; C cleans up partial state.

3. **Bounds & Ownership Rules**  
   - `allocate` and `copy_memory` are *consumed* (`FnOnce`): each called at most once, no re-entry.  
   - No borrowing across closure calls (per `FnOnce`). All state passed via closure captures (handled by caller).  
   - Rust side does *not* manage memory/resource ownership—this is delegated to the C side.  
   - **Critical guarantee**: If `allocate()` fails, `copy_memory()` is *never* invoked.  

4. **C Behavior to Preserve**  
   - `fork()` returns `pid_t` in real xv6, but here we abstract to `bool` for simplicity in the adapter layer (see note below).  
   - On failure:  
     - No child process exists.  
     - Parent’s state unchanged.  
     - C must free any partially allocated resources (e.g., via `freeproc`, `kfree`).  
   - On success:  
     - Child process is fully initialized (via `copyproc`/`copyuvm`), enqueued, and ready to run.  
     - Parent returns PID of child (handled by adapter, *not* this function).  
     - Child returns 0 (handled by scheduler/entry stub).  

5. **Edge Cases to Check**  
   - `allocate()` panicking is *not* allowed (must return `false`).  
   - `copy_memory()` may panic only if it unwinds through a `catch_unwind`—but *in kernel context, unwinding is disabled*. So closures must be `no_panic`.  
   - Both closures may be fallible (return `false`) due to resource exhaustion, memory limits, etc.  
   - Reentrancy: Neither closure may call `fork()` again (no recursion). Enforced by design (no re-entry in control flow).  

6. **Adapter Responsibilities**  
   - The *kernel adapter* (not the generated function) is responsible for:  
     - Ensuring `allocate` and `copy_memory` are called in correct order.  
     - Mapping Rust `bool` ↔ C `int`/`pid_t` externally.  
     - Handling context-switch state (e.g., kernel stack, trapframe) via side-effectful C code captured *by* the closures.  
     - Performing final child registration (e.g., `add_child`, `enqueue`) *inside* `copy_memory` or after it (if `copy_memory` succeeds).  

7. **Generated Function Responsibilities**  
   - Only:  
     - Call `allocate()`.  
     - Conditionally call `copy_memory()`.  
     - Return `bool`.  
   - *No side effects* beyond closure invocation and return value propagation.

---

**Typed Skeleton (Rust)**

```rust
pub fn fork(allocate: impl FnOnce() -> bool, copy_memory: impl FnOnce() -> bool) -> bool {
    // [Step 1] Attempt allocation
    if !allocate() {
        return false;
    }

    // [Step 2] If allocation succeeded, copy memory exactly once
    copy_memory()
}
```

> **Note**: The actual xv6 `fork` returns a `pid_t`. The `bool` return is a *contract abstraction* for this adapter—real PID handling (e.g., `return cp->pid`) is delegated to the C caller (which interprets `true` as success and extracts PID, `false` as failure). The adapter must not assume PID semantics; it is purely a control-flow & success/failure connector.
