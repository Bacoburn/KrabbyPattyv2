### Translation Brief: `end_op` (xv6 kernel log subsystem)

#### 1. **Contract & Semantics**
- **Function signature (Rust):**
  ```rust
  pub fn end_op(outstanding: i32, committing: bool) -> Option<(i32, bool)>
  ```
- **Preconditions (enforced by caller / adapter):**
  - `outstanding ≥ 1` (i.e., strictly positive; per C: “paired caller supplies a positive outstanding count”).
  - `committing` reflects the *current* global state of `log.committing` before this op (i.e., passed in for consistency).
  - The caller *must* hold the `log.lock` before calling.
  - `outstanding` and `committing` model `log.outstanding` and `log.committing`.
  - The *journal lock* (`log.lock`) is held across the critical section, per C.
- **Postconditions:**
  - If `committing == true`, **return `None`** (equivalent to `panic()` in C; panic behavior preserved).
  - Else:
    - Decrement `outstanding` by 1.
    - Return `Some((new_outstanding, do_commit))`, where:
      - `new_outstanding = outstanding - 1` (type `i32`).
      - `do_commit = (new_outstanding == 0)` (type `bool`).
  - **Adapter responsibilities:**
    - On `Some((_, true))` (i.e., last op), after returning:
      - Release the lock,
      - Call `commit()` (external C function, *without lock*),
      - Re-acquire the lock,
      - Set `committing` to `false`,
      - Wake up waiters on `&log`,
      - Release the lock.
    - On `Some((n, false))`, wake up waiters *while holding the lock*, before returning.

#### 2. **Type & Value Constraints**
- `outstanding: i32` (C uses `int`, typically 32-bit on x86).
- `committing: bool` (C uses `int` flag, interpreted as non-zero = true; Rust `bool` is `true`/`false` only).
- `do_commit: bool` in Rust (derived from `new_outstanding == 0`).
- All integer operations saturated to `i32`; no overflow possible (since `outstanding ≥ 1` and decremented once).

#### 3. **Control-Flow Steps**
1. **Guard check:**  
   - If `committing`, **panic** (or return `None` — per spec, `None` is the Rust-compatible signal to *not* proceed; the caller/adapter must panic or equivalent).  
     → **Return `None`**.

2. **Decrement & test:**  
   - Compute `new_outstanding = outstanding - 1` (with bounds check: `new_outstanding ≥ 0`; panic if < 0, though preconditions forbid this).  
   - Compute `do_commit = (new_outstanding == 0)`.

3. **Return payload:**  
   - Return `Some((new_outstanding, do_commit))`.

4. **Adapter-side follow-up (not in this function):**  
   - If `do_commit == true`:
     - Release `log.lock`,
     - Call `commit()`,
     - Re-acquire `log.lock`,
     - Set `committing = false`,
     - Wakeup `&log`,
     - Release `log.lock`.
   - Else (i.e., `new_outstanding > 0`):
     - Wakeup `&log` *while holding the lock*, then release.

#### 4. **Edge Cases to Check (in adapter or caller)**
- `outstanding == 0`: **invalid input** (violates precondition); *adapter or caller must ensure `outstanding ≥ 1`* (C assumes this; no check in `end_op`).
- `committing == true`: return `None`; do *not* decrement (C panics if this happens).
- `outstanding == 1`: after decrement, `new_outstanding == 0` → `do_commit = true`.  
  → Adapter must perform full commit sequence.

#### 5. **Rust Implementation Responsibilities**
- **Function (`end_op`) must:**
  - Be `pub fn` (visible outside module).
  - Use `i32` for counts, `bool` for flags.
  - Panic or return `None` on `committing == true`.  
    → *Recommended:* panic directly (to preserve C semantics) or return `None` and have adapter panic.  
    → **Given contract specifies `Option<(i32, bool)>`, we return `None`**, so adapter decides how to signal fatal error (e.g., `unwrap_or_else(|| panic!(...) )`).
- **No lock handling in this function.** Lock discipline is enforced by caller/adapter.

#### 6. **Skeleton Code (Typed Outline)**

```rust
// Assumes `commit()` is declared elsewhere (C extern or mock).
// extern "C" { fn commit(); }

/// Models xv6 `end_op`. Must be called *with* `log.lock` held.
/// Returns `None` if committing (fatal), else `(new_count, do_commit)`.
pub fn end_op(outstanding: i32, committing: bool) -> Option<(i32, bool)> {
    // TODO: Check `committing` → panic or return None
    // TODO: Decrement `outstanding`, compute new count and do_commit flag
    // TODO: Return payload
}

// Adapter (not in this function) handles:
// - Acquiring/releasing `log.lock`,
// - Calling `commit()` when `do_commit`,
// - Wakeup `&log`.
```

> ✅ **Key**: `end_op` is *purely data-transforming*; concurrency/lock/wakeup behavior is handled by the **kernel adapter**, per C’s `acquire()`/`release()` around the critical section and the explicit external `commit()` call.
