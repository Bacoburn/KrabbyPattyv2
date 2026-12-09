# Translation brief — xv6 `nameiparent` (C → Rust)

**Purpose of this document:** a self-contained, numbered brief for a *second* request in which the finished implementation is written. Everything below is a constraint, not a solution. The C source and the target signature in §3 are **reference data**: they must be honored, not "improved."

---

## 1. Scope

Translate one small kernel helper from the xv6 x86 kernel into a `no_std`, generic Rust function that dispatches through an injected resolver callback. The unit of translation is a **single generated function**; the inode-walking logic behind it is *not* in scope and is assumed to exist behind the `lookup` closure supplied by the kernel adapter.

Non-goals (do **not** implement in this pass):

- `namei`, `namex`, `nameiparent` path walking, component iteration, slash splitting.
- `ilock`/`iunlock`, `iroot` access, refcount or lock-order changes.
- Changing the return convention, error codes, or the `name` buffer layout.
- Any `unsafe`, any `alloc`, any trait that requires unwinding.

---

## 2. C reference source

```c
// Return the parent-directory inode of the file named by path, and copy the
// final path component into the caller-supplied buffer `name`.
int
nameiparent(char *path, char *name)
{
  return namex(path, 1, name);
}
```

Observable C behavior to preserve:

- The second argument to the resolver is the literal constant `1`, i.e. the `nameiparent` flag is **not** a parameter of `nameiparent`.
- The return value is passed through **unchanged**: no conversion, no clamping, no sign adjustment, no `-1`/`0` normalization.
- Argument evaluation order and side effects: there are none in C beyond the call itself.

---

## 3. Target contract (authoritative)

```rust
pub fn nameiparent<T, R>(
    path: T,
    name: T,
    lookup: impl FnOnce(T, bool, T) -> R,
) -> R
```

Hard requirements:

1. `lookup` is invoked **exactly once**. Zero calls and two or more calls are both contract violations.
2. The three arguments are passed positionally as `(path, true, name)` — path first, flag second, name third.
3. The middle argument is the Rust `bool` literal `true`. It must not be derived from `path`, from `name`, or from any runtime state.
4. The value returned by `lookup` is returned **verbatim**; no mapping, no `?`, no default.
5. No panic path may be introduced (see §6.4).

---

## 4. Type mapping and integer widths

| C | Rust (generated fn) | Width / layout notes |
|---|---|---|
| `char *path` | `T`, bound at monomorphization by the adapter | Pointer-width; the adapter decides between `&'static [u8]`, `*const c_char`, `&str`, etc. The generated fn must stay agnostic. |
| `char *name` | same `T` as `path` | Both are the *same* type parameter — do not introduce a second parameter unless the contract is amended. |
| `int nameiparent` (C `int`, 0/1) | `bool` | xv6 `int` is 32-bit signed (`i32`); the FFI boundary converts `bool ⇄ c_int`. The generated fn uses `bool` only. |
| `int` return | `R` | Adapter instantiates `R = c_int` (`i32`) to match the C ABI. |
| `MAXPATH` / `MAXNAMELEN` | not referenced here | Buffer bounds live entirely in the adapter (§7). The generated fn performs no length checking. |

Rules:

- Do not widen `R` to `usize`/`isize`; do not add `Try`, `Result`, or `Option` wrappers.
- Do not add `where T: Copy` / `Clone` bounds. The contract moves `T` into `lookup`; requiring more than the signature implies is a defect.
- Keep the generic parameters exactly `<T, R>` in that order so the name resolves identically at the call site.

---

## 5. Control-flow steps

1. **Accept** `path: T`, `name: T`, `lookup: impl FnOnce(T, bool, T) -> R` by value.
2. **Construct the flag.** Produce the constant `true`. No conditional expression, no lookup of `path`, no comparison against `/`.
3. **Invoke `lookup` exactly once**, in argument order `(path, true, name)`. Do not inspect, split, validate, or truncate `path` beforehand.
4. **Bind the result** to a local and return it. No transformation.
5. **Never re-enter.** There is no loop, no recursion, no retry-on-error, no fallback path. The function has exactly one exit.

If step 3 is the only statement in the body, that is the correct shape. Any additional branch in the generated function is a contract violation unless §9 confirms otherwise.

---

## 6. Bounds, ownership, and safety rules

6.1 **Ownership.** `path` and `name` are moved into `lookup` by the call in §5.3. After that call the generated fn must not use them. Because `T` is unconstrained, the generated fn cannot clone, deref, or index them — and must not attempt to.

6.2 **No aliasing assumption.** The contract permits `path` and `name` to be the same `T` value, and permits `name` to point into the same buffer as `path`. The generated fn must not assume they are distinct or disjoint.

6.3 **`FnOnce` is consumed.** The closure is moved on the single call. Do not store it, do not wrap it in another closure, do not pass it to a second function.

6.4 **Panic-freedom.** xv6 has no unwinding; a panic is a kernel abort. The generated body must contain no indexing, slicing, arithmetic that can overflow, `unwrap`, `expect`, `assert!`, or integer division. In a release kernel build with `overflow-checks` off this is silent, but the generated code must be correct under debug checks too.

6.5 **No allocation, no I/O, no logging.** The body must not reference `alloc`, `fmt`, `println!`, or any global.

6.6 **`inline` / codegen.** Mark `#[inline]` so the wrapper collapses at monomorphization; do not add `#[no_mangle]`, `extern "C"`, or `unsafe` — the `extern "C"` shim belongs to the adapter (see §7).

---

## 7. Responsibility split

**Kernel adapter owns:**

- Instantiating `T` and `R` (`T = *const c_char` or `&[u8]`, `R = c_int`) and providing the `extern "C"` shim that calls this function.
- All path semantics: leading-`/` handling, component walking, `iroot` selection, `ilock`/`iunlock`, refcounts.
- Writing the final component into the caller's `name` buffer, including NUL termination and any `MAXNAMELEN`/`MAXPATH` truncation or `-1` return.
- Converting the `bool` flag to the C `int` 0/1 at the FFI boundary, and back if needed.
- Deciding whether `lookup` is `nameiparent`-style (parent inode) or `namei`-style (file inode) and enforcing that choice.

**Generated function owns, and nothing else:**

- Hard-coding the `nameiparent` flag to `true`.
- Forwarding `(path, true, name)` to `lookup`.
- Returning the resolver's result unchanged.

**Open question to settle in the second pass (do not guess silently):** the signature as given makes this a pure flag-hardening wrapper — the parent/child split happens inside `lookup`. If the intent were for the generated function to perform the split itself, `name` would have to be a writable buffer (`&mut [u8]`) and `lookup` would receive the *parent* path. Confirm which is intended before adding any logic; the signature in §3 is the one to implement unless explicitly amended.

---

## 8. Edge cases to verify

| # | Case | Expected |
|---|---|---|
| 1 | `path` empty | forwarded untouched; resolver decides |
| 2 | `path` with no `/` | forwarded untouched |
| 3 | `path` ending in `/` | forwarded untouched |
| 4 | `path` all slashes (`"/"`, `"//"`) | forwarded untouched |
| 5 | `name` buffer too small for the final component | resolver's error propagates verbatim |
| 6 | `path == name` (same buffer) | must not panic or double-consume |
| 7 | `lookup` returns a negative `i32` (`-1`) | returned unchanged, sign preserved |
| 8 | `lookup` returns `0` | returned unchanged; must **not** be treated as failure by the wrapper |
| 9 | `lookup` panics | propagates as a kernel abort; the wrapper must not catch it |
| 10 | call-count | exactly one invocation, asserted in tests, not in kernel code |
| 11 | `T` is a zero-sized type | still compiles; flag still `true` |
| 12 | `R` is not `i32` | wrapper still compiles (generic), adapter instantiation is what fixes it |

---

## 9. Typed skeleton for the second pass

```rust
// kernel/nameiparent.rs
// Translated from: xv6 sysfile/proc.c :: nameiparent
// Contract: call `lookup` exactly once with (path, true, name); return R verbatim.

#![no_std]
#![forbid(unsafe_code)]
#![deny(clippy::missing_safety_doc)] // unused here; kept to force an explicit waiver

/// Resolve the parent directory of `path`, writing the final path component
/// into the caller's `name` buffer.
///
/// `lookup` is the kernel adapter's resolver (xv6 `namex`). The `nameiparent`
/// flag is fixed to `true` by this function and is not caller-configurable.
///
/// # Panics
/// Panics only if `lookup` panics. This function introduces no panic path.
#[inline]
pub fn nameiparent<T, R>(
    path: T,
    name: T,
    lookup: impl FnOnce(T, bool, T) -> R,
) -> R {
    // ---- PASS 2: implementation goes here ----
    // Constraints repeated from the brief:
    //   * exactly one call to `lookup`
    //   * middle argument is the literal `true`
    //   * argument order is (path, true, name)
    //   * return value is returned unchanged
    //   * no branching on `path`, no indexing, no arithmetic, no allocation
    todo!("nameiparent: implement per translation brief §5")
}
```

Second-pass checklist, to be satisfied in the body above:

- [ ] Body contains exactly one call expression invoking `lookup`.
- [ ] No `if`, `match`, loop, `?`, or `let ... else` keyed on `path`.
- [ ] No coercion applied to the result of type `R`.
- [ ] `cargo clippy -- -D warnings` clean with `T` instantiated as both a `Copy` and a non-`Copy` type.
- [ ] Unit tests for rows 1–9 of §8 using a counting mock closure.

---

## 10. Verification hooks (adapter-side, not generated code)

- A test harness that supplies a closure incrementing a static counter and asserting the counter equals `1` after each case.
- A test that supplies `lookup` returning `i32::MIN`, `-1`, `0`, and `i32::MAX` and asserts bit-identical pass-through.
- A compile-fail test asserting the function remains generic over an unconstrained `T` (e.g. instantiated with a non-`Clone` type).
