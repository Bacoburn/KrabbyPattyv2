# Translation brief: `iunlockput` (xv6 x86 kernel)

## 0. Reference C contract (data, not implementation)

```c
// given an i-locked inode, unlock it and release the reference
void
iunlockput(struct inode *ip)
{
  iunlock(ip);
  iput(ip);
}
```

The C function has **no return value**, takes **one inode token**, and performs **exactly two side-effecting calls in a fixed order**: unlock, then put. It owns no state; the operations and any state they need are supplied by the caller/adapter.

---

## 1. Control-flow steps to encode in the generated function

1. Receive the inode token `inode` and the two operation closures `unlock`, `put`.
2. Invoke `unlock(inode)` — this is the first side effect, mirroring `iunlock(ip)`.
3. Invoke `put(inode)` — this is the second side effect, mirroring `iput(ip)`.
4. Return `()` (unit). Do not branch, loop, or add locking.

The ordering in steps 2–3 is the entire semantic content of the function. It must not be reordered, merged, conditionally skipped, or wrapped in additional synchronization.

## 2. Exact signature and type widths

```rust
pub fn iunlockput<T: Copy>(
    inode: T,
    unlock: impl FnOnce(T),
    put: impl FnOnce(T),
)
```

- `T` is the inode-token type, chosen by the adapter. It is generic; the generated function must not constrain it beyond `Copy`.
- `inode` is passed **by value** (owned), not by reference.
- `unlock` and `put` are `FnOnce(T)`: each consumes one token argument. They return `()`; if the underlying C operations return something, the adapter must discard it before the closure boundary.
- Return type is unit.
- No integer widths appear in the generated signature. If the adapter represents the token as a raw pointer or an index, it must use the platform-correct width (x86_64: `usize`/`uintptr_t` = 64-bit; x86: 32-bit). That choice is an **adapter** responsibility, not this function's.

## 3. Bounds and ownership rules

- Bound: `T: Copy` only. Do not add `Clone`, `Send`, `Sync`, `Default`, or `PartialEq` bounds; `Copy` already implies `Clone`.
- Ownership of `inode`: the function owns the token value on entry. Because `T: Copy`, passing it into `unlock` copies it, and passing the same value into `put` copies it again. The two closures must receive **the same original token value**, with no transformation, rebasing, offsetting, or re-derivation between the two calls.
- The closures take ownership of their argument. The generated function must not attempt to use `inode` after handing it to `put` (it doesn't need to, but the rule keeps the contract clean).
- No `Drop` logic belongs in the generated function. If the token type has a `Drop` impl, that is the adapter's concern; this function must not introduce one.
- The closures are `FnOnce`, so they may be consumed. Do not require `Fn`/`FnMut`.

## 4. C behavior to preserve

- **Order:** `iunlock` strictly before `iput`. In xv6, `iunlock` releases the sleeplock held on the inode; `iput` drops the reference and may free/recycle the inode. Calling `put` first could release the last reference before the lock is released, which is a use-after-free in C. Preserve the order so the lock is released while the inode is still valid.
- **Same token:** both operations act on the identical inode. Do not substitute a derived index, a `&mut` borrow, or a wrapped copy that changes the identity.
- **No extra effects:** no acquire/release, no panic path, no early return. The C function is two straight-line calls.
- **Void return:** match with unit.

## 5. Edge cases to check (in the second pass / tests)

- The token given to `unlock` and to `put` is bit-identical to the input `inode`.
- `unlock` is invoked exactly once and before `put`, even if `put` would panic — if `unlock` panics, `put` must not run (this matches C: a panic/abort in `iunlock` would prevent `iput`).
- No hidden double-call: each closure is called once.
- The function compiles for `T` = pointer-sized integer, raw pointer newtype, or small index type, provided `T: Copy`.
- No accidental move that would prevent the second use (guaranteed by `Copy`).

## 6. Responsibility split

**Kernel adapter owns:**
- Choosing the concrete `T` (e.g., `*const Inode`, a `Copy` newtype over `usize`, or an inode-table index).
- Providing `unlock` and `put` closures that capture the real xv6 state (inode table, sleeplock, device/backing pointers) and call the genuine `iunlock`/`iput` logic.
- Any integer-width correctness for the token representation.
- Deciding what happens if the underlying operations can fail (in C they don't return errors here; keep them infallible at this boundary).

**Generated `iunlockput` owns:**
- Only the ordering: call `unlock` then `put`.
- Passing the unchanged `inode` token to both.
- Returning unit. It must not inspect, validate, lock, or transform the token.

---

## 7. Typed skeleton (body intentionally empty)

```rust
/// Translate of xv6 `iunlockput`: release the inode sleeplock, then drop the
/// inode reference. The adapter supplies the real `iunlock`/`iput` behavior as
/// `unlock`/`put`; this function only fixes the order and passes the same
/// original token to both.
pub fn iunlockput<T: Copy>(
    inode: T,
    unlock: impl FnOnce(T),
    put: impl FnOnce(T),
) {
    // Step 1: unlock(inode)   -- must run first, mirrors iunlock(ip)
    // Step 2: put(inode)      -- must run second,  mirrors iput(ip)
    // Body to be filled in the second pass. Do not reorder or add effects.
    let _ = (inode, unlock, put);
    unimplemented!("second-pass body for iunlockput")
}
```

The `let _ = ...` line exists only to silence unused-variable warnings in the skeleton; it is not part of the semantics and should be removed when the real body is written.
