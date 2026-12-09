# Translation brief: `namei` (xv6 C → Rust)

## 1. Role and responsibility split

- **Generated function (`namei` below)**: a *pure dispatch shim*. Its entire job is to invoke the caller-supplied `lookup` closure exactly once with the triple `(path, false, name)` and return the closure's result unchanged. It performs **no** path parsing, **no** buffer manipulation, **no** error mapping, and **no** loops.
- **Kernel adapter (out of scope here, do not generate)**: allocation/initialization of the C `path` buffer and scratch `name` buffer (xv6 `PATHLEN` semantics), implementation of the actual xv6 `namei` algorithm (fetchstr, icopy, walking, `create` semantics beyond this fixed `false`), and any conversion of `T`/`R` to/from C types. The generated function never inspects the *contents* of `path` or `name`.
- This matches the C call shape `namei(char *path, int create)` with `create = 0`, but inverts control: the traversal logic lives in the `lookup` closure the adapter supplies. The `false` is the `create` flag; the C behavior to preserve is *lookup without create*.

## 2. Exact signature (do not alter)

```rust
pub fn namei<T, R>(
    path: T,
    name: T,
    lookup: impl FnOnce(T, bool, T) -> R,
) -> R
```

- Two generic parameters `T`, `R`; three parameters. No `unsafe`, no `Option`, no `Result`, no lifetime bounds.
- **Integer widths**: none appear in the signature. `bool` is Rust's `bool` (1 byte, values `false`/`true` only). Do **not** introduce `c_int`, `i32`, `u8`, or xv6's `int`/`char` types in this function; if the C contract needs `create` as an `int`, that conversion belongs to the adapter.

## 3. Control-flow steps (the whole function)

1. Accept `path`, `name`, `lookup` **by value** (they are moved in; no `&`, no `Copy`/`Clone` assumption).
2. Construct the argument tuple in the fixed order `(path, false, name)`. The middle argument is the literal `false` — never derived, never a parameter, never negated.
3. Call `lookup` **exactly once**. No loop, no recursion, no retry (C `namei`'s internal loop and its `".."` special-casing are *not* reproduced here; they belong to the closure).
4. Bind the closure's return value and return it **unchanged**: same type `R`, same value, no coercion, no unwrap, no mapping of sentinel error codes (e.g. do not translate `-1` to `None`).
5. There is no step 5: no early return, no panic path, no allocation, no logging.

## 4. Ownership and bounds rules

- `path: T` is moved into `lookup` as the first argument; after the call the function no longer owns it. Same for `name: T` (third argument) and `lookup` itself (it is consumed — that is why `FnOnce` is mandatory).
- No bounds checking exists or is possible: `T` is opaque, so do not add `AsRef<[u8]>`, `index`, slicing, `len`, or any length argument. `PATHLEN`-style bounds are enforced by the adapter.
- Drop order: leave it to the compiler; do not add explicit `drop` calls.
- The function must be usable in `no_std`/`core` contexts: no `std` imports.

## 5. C behavior to preserve

- The `create` flag is fixed to `false` (C `0`): lookups must never trigger creation of a missing inode. The adapter's closure enforces the real semantics; this function only guarantees the literal is passed.
- Argument order matches the C contract `(path, create, name)`.
- Return identity: whatever the closure produces (`R` = pointer, error code, unit, etc.) is what `namei` yields. In particular, do not impose xv6's convention that failure is `-1`/`0`; that convention is the closure's business.

## 6. Edge cases to check in the second pass / tests

- `lookup` is invoked **exactly once** — verify with a counter or a closure that panics on second entry. Do not "helpfully" retry on failure, as C `namei` does internally.
- `R = ()`: the wrapper must still type-check and propagate unit.
- `R` is a pointer-like or error-like integer type (via the adapter): value must pass through bit-identically.
- `T` instantiated at different types for different call sites (monomorphization): no shared state, no `static`.
- Panic safety: if `lookup` panics, the unwind behavior is the default; do not add `catch_unwind` or `resume_unwind`.
- No `unsafe` is needed; if the second-pass body contains `unsafe`, it is a bug against this contract.

## 7. Typed skeleton (body left for the second pass)

```rust
/// Dispatch shim for xv6 `namei` with `create == 0`.
///
/// Calls `lookup` exactly once with `(path, false, name)` and returns its
/// result unchanged. Path/name contents are never inspected here.
#[inline]
pub fn namei<T, R>(
    path: T,
    name: T,
    lookup: impl FnOnce(T, bool, T) -> R,
) -> R {
    // SECOND PASS: construct the tuple (path, false, name) in this order,
    // call `lookup` exactly once, and return the result unchanged.
    // No loops, no retries, no error mapping, no unsafe.
    todo!()
}
```

Note for the second pass: `#[inline]` is optional; keep it if the adapter wants zero-cost forwarding, but do not change the signature or add attributes that alter generics.
