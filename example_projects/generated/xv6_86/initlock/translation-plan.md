# Translation brief: `initlock` (xv6 x86 `kernel/spinlock.c`)

## 0. Reference data (do not restate in output)

```c
void
initlock(struct spinlock *lk, char *name)
{
  lk->name = name;
  lk->locked = 0;
  lk->cpu = 0;
}

// kernel/spinlock.h
struct spinlock {
  uint locked;       // Is the lock held?
  char *name;        // Name of lock.        (debug)
  struct cpu *cpu;   // The cpu holding the lock. (debug)
  uint pcs[10];      // Saved caller PCs.    (debug)
};
```

The C function is three independent stores to distinct fields. It performs no load of `lk`, no locking, no interrupts, no indexing, no allocation, and it does **not** touch `pcs`.

---

## 1. Target signature and integer widths

```rust
pub fn initlock<T>(name: T, assign: impl FnOnce(T, u32, Option<T>));
```

| C entity | C type | Rust entity | Width / shape |
|---|---|---|---|
| `name` argument | `char *` | `name: T` | opaque; width decided by the adapter's `T` (e.g. `*const c_char`, `usize`, `u32`) |
| `lk->locked` | `uint` (x86: 32-bit unsigned) | second closure param | **exactly `u32`** — the literal passed must be `0u32`, not `0usize`/`0` inferred |
| `lk->cpu` | `struct cpu *` / `char *` | third closure param | **exactly `Option<T>`**, value `None` ≡ C `0` |
| `lk->pcs` | `uint[10]` | *not represented in the signature* | out of scope for this function |
| return | `void` | `()` | no `Result`, no `Option`, no `!` |

Rules on the signature:

- The function is generic over `T` with **no trait bounds**. Do not add `Copy`, `Clone`, `Send`, `Sized`-relaxations, or `Drop`-related bounds. `T` is used twice (once for `name`, once for the `owner` slot of the type), so a non-`Copy` `T` must still compile: the value is moved into `assign` and never used afterwards.
- Do not widen `u32` to `usize`, and do not introduce any `as` cast inside this function.
- The function is `pub` but not `unsafe`, not `const`, not `extern "C"` (the `extern "C"` shim, if any, belongs to the adapter layer).

---

## 2. Control-flow steps (the generated body)

1. **No precondition checks.** Do not null-check `name`, do not assert anything about `lk`, do not validate alignment, do not `debug_assert!`. C has no such check; adding one changes behavior for the `name == 0` case.
2. **Exactly one call to `assign`**, in statement position, with arguments in this order: `(name, 0u32, None)`.
   - The call must be unconditional, reached on every control path (there is only one path).
   - Because `assign` is `FnOnce`, the single call is the only legal use; the body must not capture `assign` in a closure, loop, iterator adapter, or deferred expression.
   - Arguments are passed **by value**; do not borrow (`&name`), do not clone, do not wrap in `Some`/`Box`.
3. **`None` for the owner slot is mandatory.** Do not substitute `Some(name)`, `Some(0)`, or anything else. `None` is the encoding of the C `lk->cpu = 0` NULL store.
4. **Return `()`.** No tail expression beyond the call; no early return; no `loop`.
5. **No memory operations of its own.** The body must not dereference, write, read, zero, `copy`, `memset`, or otherwise access a `spinlock`. All field stores happen inside the closure supplied by the adapter.
6. **No side effects beyond the single callback invocation:** no `hold_locks`, no `acquire`, no `push_off`/`pop_off`, no interrupt mask manipulation, no allocation, no panic path, no `unreachable!`, no logging.

---

## 3. Bounds and ownership rules

- **Bounds:** none apply. `initlock` does no indexing; in particular it must not enumerate, clear, or length-check the 10-element `pcs` array. Any code that touches `pcs` belongs to `push_off`/`pop_off`/`printlock`, not here.
- **Ownership of `name`:** the function receives `T` **by value** and transfers it exactly once into `assign`. It does not retain, copy, store, or drop it. The lifetime of the pointee (C: a `char *` naming a string literal or a `char[]`) is unchanged: the translation must not take ownership of, clone, or leak the underlying string. If `T` is a raw pointer, no aliasing guarantees are added or removed here.
- **Ownership of the lock:** the lock object is borrowed by the adapter's closure, never owned by this function. `initlock` cannot express "this lock is now initialized" as a type-level fact; that remains an adapter-level invariant.
- **Reentrancy / ordering:** `assign` is invoked once and not re-entered. The body does not rely on any ordering between the three stores; C's store order (`name`, `locked`, `cpu`) is preserved by the adapter's closure, not by this function.
- **Purity of the callback contract:** the function must not assume `assign` is `Copy`, `Fn`, or `mut`; it must not call it twice even if it is `Copy`.

---

## 4. C behavior to preserve (acceptance invariants)

1. After `initlock`, the lock's `locked` field is 0 (unheld) and its owner field is NULL — i.e. the lock is in the "just initialized, not held" state.
2. `name` is set to the caller-supplied value verbatim (including a NULL `name`, if the caller passes one).
3. **`pcs[0..10]` is byte-for-byte unchanged.** This is the load-bearing invariant: re-initializing a lock that previously recorded a PC stack must leave that stale stack in place. A whole-struct assignment (`*lk = Spinlock::zeroed()`) or a `memset` of the lock would violate it and is forbidden.
4. The function is idempotent: calling it twice with the same arguments leaves the lock in the same state (given no concurrent holder).
5. Calling `initlock` on a lock that is currently held silently clobbers `locked` back to 0. Preserve this — do not add a "lock already held" trap, panic, or debug assert. Concurrent-hold is a caller-side data race in C and remains a caller-side obligation here.
6. No synchronization edge is created or consumed: `initlock` neither acquires nor releases, and does not imply a memory barrier beyond what C's plain stores give on x86.

---

## 5. Responsibility split

**Kernel adapter (outside this function):**

- Chooses the monomorphization of `T` (e.g. `T = *const c_char` or `T = usize`) and the concrete `spinlock` layout.
- Supplies the closure that performs the three field stores into the `spinlock` at the correct offsets, using the same widths as C: a 32-bit store for `locked`, pointer-width stores for `name` and the owner field, `volatile`/non-atomic writes if the surrounding code requires it.
- Performs field-wise stores only; must **not** zero the whole struct or the `pcs` array (see invariant 3).
- Guarantees the `&mut` / raw-pointer view of `lk` is valid, correctly aligned, and that no other CPU or trap context is concurrently using the lock (C's UB precondition is unchanged).
- Handles the UP vs SMP divergence: on `SMP` builds the owner field is `struct cpu *`; on UP builds where `cpu` is compiled out, `None` must simply be dropped by the closure. The generated function is unaware of this.
- May provide an `extern "C"` wrapper for existing C callers; that wrapper, not `initlock`, decides on name-string lifetime.

**Generated function (this pass):**

- Encodes exactly the call shape: one invocation, `(name, 0u32, None)`, return `()`.
- Contains no unsafe block, no pointer arithmetic, no width assumptions, no control flow, no checks.

---

## 6. Edge cases to check in the second pass

- `name` is a null/zero pointer: must not panic, must not be rejected, must be forwarded unchanged.
- `T` is not `Copy`: must still compile with a single move and no use-after-move.
- `assign` is a closure that captures by move: must compile with `FnOnce` and be called once.
- The lock was previously held and `pcs` is non-zero: after the call, `locked == 0` and all ten `pcs` entries unchanged (this is the regression test for the zeroing mistake).
- The lock was previously held with a non-NULL `cpu`: after the call the owner field is NULL.
- Repeated calls with the same `name`: state converges to the same triple each time.
- Type-width check: `locked` receives a 32-bit zero; no implicit widening to 64-bit on x86-64 builds.
- Negative check: the function must not compile to any load from the lock object.

---

## 7. Typed skeleton (body left for the second pass)

```rust
/// Translate of `initlock(struct spinlock *lk, char *name)`.
///
/// Contract: calls `assign` exactly once with the original `name`,
/// `locked = 0u32`, and `owner = None`. The saved caller PCs
/// (`pcs[0..10]`) are not observable here and must not be clobbered;
/// all field stores are performed by `assign` in the kernel adapter.
pub fn initlock<T>(name: T, assign: impl FnOnce(T, u32, Option<T>)) {
    // TRANSLATION-BODY: implement per brief §2.
    //
    // Step 1  no precondition checks, no null test on `name`
    // Step 2  single, unconditional invocation of `assign`
    //         argument order: (name, 0u32, None)
    // Step 3  owner slot is `None` (C `lk->cpu = 0`)
    // Step 4  return unit; no tail expression, no early return
    // Step 5  no access to the spinlock object from this function
    // Step 6  no locking, no interrupt control, no allocation, no panic path
}
```

Out of scope for this pass: `hold_locks`, `acquire`, `release`, `holding`, `push_off`, `pop_off`, `printlock`, and the `LOCK`/`push_off` macros.
