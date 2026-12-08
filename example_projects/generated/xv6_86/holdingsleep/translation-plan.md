**Translation Brief: `holdingsleep`**

1. **Control-flow Steps**  
   - Step 1: Check `locked`.  
     - If `false`, immediately return `false` (no further operations, especially no PID fetching).  
   - Step 2: If `locked` is `true`, invoke `current_pid()` exactly *once*.  
   - Step 3: Compare the result of `current_pid()` to `owner`.  
   - Step 4: Return the result of the comparison as `bool`.

2. **Signature & Type Constraints**  
   - `pub fn holdingsleep(locked: bool, owner: i32, current_pid: impl FnOnce() -> i32) -> bool`  
   - All integers are **32-bit signed** (`i32`) with *no implicit sign extension*.  
   - `current_pid` is a closure that must be called *at most once*, only when `locked == true`.

3. **Bounds & Ownership Rules**  
   - `current_pid` is consumed by value (`FnOnce`); caller must guarantee it is movable and callable once.  
   - No heap allocation, no panicking in safe code: `FnOnce` must not unwind (C-compatible contract).  
   - No mutable state is accessed; `holdingsleep` is pure *except* for the side effect of calling `current_pid`.

4. **C Behavior to Preserve**  
   - The underlying sleep lock’s internal spinlock is held by the caller (e.g., via `acquiresleep`), so this function is *non-blocking* and *atomic* with respect to that lock.  
   - `locked` reflects whether the sleep lock is held — this is *already determined* by the caller (e.g., by inspecting `sl->locked`).  
   - `owner` is the PID that *currently* holds the lock (if any).  
   - If the lock is not held (`locked == false`), the function *must not* call `current_pid()` (avoid unnecessary work and side effects).  
   - If the lock *is* held (`locked == true`), `current_pid()` is called exactly once to determine *who* holds it, and the result is compared to `owner`.  
     - Return `true` if the current holder (PID from `current_pid()`) *equals* `owner`, else `false`.

5. **Edge Cases to Check**  
   - `locked == false`: short-circuit before `current_pid()` invocation.  
   - `locked == true` but `owner == -1` (e.g., sentinel for “unowned”): still compare; no special handling.  
   - `current_pid()` returning negative values (valid in xv6 for some error states): compare as signed `i32`.  
   - `current_pid()` must not be called if `locked == false` — *enforced by control flow*, not just documentation.  
   - No assumption about `current_pid()`’s internal behavior beyond its contract; treat it as opaque and side-effecting.

6. **Responsibilities**  
   - **Generated function (`holdingsleep`)**:  
     - Implement the control flow precisely.  
     - Ensure `current_pid` is called at most once.  
     - Preserve `bool` semantics: `false` ↔ `0`, `true` ↔ non-zero (standard Rust → C ABI).  
   - **Kernel adapter (caller)**:  
     - Ensure `locked` and `owner` are consistent with the *actual* state of the sleep lock *while the internal spinlock is held*.  
     - Provide a `current_pid()` closure that returns the current process’s PID (e.g., via `myproc()->pid`), under the assumption the spinlock prevents preemption/migration.  
     - Guarantee the sleep lock spinlock is held *during the entire call* (no unlock before `holdingsleep` returns).  

7. **Typed Skeleton (Body Omitted)**  
   ```rust
   pub fn holdingsleep(
       locked: bool,
       owner: i32,
       current_pid: impl FnOnce() -> i32,
   ) -> bool {
       // TODO: Implement per control flow
   }
   ```  
   *No match/branch hints required — use idiomatic `if` control flow.*
