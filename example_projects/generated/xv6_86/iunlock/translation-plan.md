# Translation Brief: xv6 `iunlock`

## 0. Reference data and scope

The C source and the stated contract are reference data only. This brief describes the Rust target; it does not restate the C implementation. Where the brief makes an assumption about the C side (marked **[confirm]**), the second pass must resolve it against the actual source rather than against the brief.

Target signature (fixed, do not alter):

```rust
pub fn iunlock<T: Copy>(
    inode: Option<T>,
    holding: impl FnOnce(T) -> bool,
    references: impl FnOnce(T) -> i32,
    unlock: impl FnOnce(T),
) -> bool
```

## 1. Control-flow steps

1. **Null gate.** Match on `inode`. The `None` arm returns `false` immediately. No closure is constructed, invoked, or even observed. In particular `holding`, `references`, and `unlock` must have zero call count on this path.
2. **Holding gate.** On `Some(token)`, invoke `holding(token)` exactly once and bind the result. If the result is `false`, return `false` immediately. Do not invoke `references` and do not invoke `unlock`.
3. **Reference-count read.** Only when `holding` returned `true`, invoke `references(token)` exactly once and bind the `i32` into a local. The read must be a single invocation; the value is reused, not re-fetched.
4. **Signed threshold test.** Compare the bound `i32` against `1` using signed less-than. If `references_result < 1`, return `false` without invoking `unlock`. This is the only arithmetic-free comparison in the function; do not introduce `checked_*`, `wrapping_*`, or any arithmetic.
5. **Unlock and success.** Otherwise invoke `unlock(token)` exactly once, then return `true`.

The evaluation order in steps 2–4 is part of the observable behavior. Reordering, short-circuit elision across calls, or speculative evaluation of `references` would change behavior if the adapter's closures have side effects (logging, volatile loads, counters).

## 2. Integer widths and types

- `references` returns **`i32`**. This mirrors a C `int` on xv6 (LP32-target x86; 32-bit signed). Do not widen to `i64`, `isize`, or `usize`, and do not narrow to `i16`.
- The threshold comparison must be **signed**. `< 1` on a signed type covers zero *and* negative values. Converting the result to an unsigned type before comparison would silently change the outcome for negative inputs, which is exactly the class of bug this translation must avoid.
- The return type is `bool`, not `i32` and not `()`. See §5 on the deliberate divergence from C.
- `T` is the inode token type and is bounded by `Copy` only. No `Clone`, no `Drop`, no `Sized` beyond what `T: Copy` implies, no lifetime parameter.

## 3. Ownership and bounds rules

- **C owns the inode.** The `Option<T>` token is a borrowed, non-owning handle produced by the adapter. The generated function must not drop it, free it, dereference it as a raw pointer, or attempt to reconstruct a `&mut`.
- **`T: Copy` is load-bearing.** The token is moved into three separate `FnOnce` closures across the three call sites. `Copy` is what allows the same value to be passed by move to each without a borrow conflict. Do not replace `Copy` with `&T` parameters or add lifetimes.
- **Token identity.** Every closure must receive the *same* token value. Under `Copy` this is value-preserving; if `T` wraps a pointer, all three closures see the same address. This is an invariant to test, not an assumption (§6, case 7).
- **No bounds work.** There is no array indexing, no slice, no length field, and no user-supplied count in this function. The `Option` gate in step 1 is the only validity-shaped check. Do not add pointer validation, alignment checks, or range checks here.
- **No panic paths.** The generated function must contain no `unwrap`, `expect`, `panic!`, `assert!`, indexing, `unreachable!`, or integer overflow that could trap in debug builds. All error signaling is via the `bool` return.

## 4. Responsibility split

**Kernel adapter owns:**
- Turning a C `struct inode *` into `Option<T>`, mapping `NULL` to `None`. This is the only place the null check's *cause* originates.
- The body of `holding`: reading and testing the lock state, including any volatile/atomic load and any memory-ordering requirement.
- The body of `references`: the single load of the reference count field, including volatile semantics.
- The body of `unlock`: releasing the lock, including any `panic("iunlock")` or equivalent C-side abort. **The panic belongs here, not in the generated function.**
- Any FFI surface: `#[no_mangle]`, `extern "C"`, `repr(C)` shims, and conversion between `T` and the raw pointer type.
- Any decision about whether a negative count is a bug to report versus a status to return.

**Generated function owns:**
- The `None` early return and its zero-call side effect.
- The call ordering and call counts of the three closures.
- The signed `< 1` test.
- Mapping the combined result to a single `bool`.

If the C source contains a `panic` inside `iunlock` rather than in an unlock helper, that is a contract conflict: record it and route the panic through the `unlock` closure or a fourth adapter-supplied callback rather than inlining it. **[confirm]**

## 5. C behavior to preserve, and where it diverges

- Preserve: the reference count is read **once**, not re-read after the holding check.
- Preserve: no unlock on the failure path. C's typical `iunlock` unconditionally releases; this contract does not. That is a deliberate semantic change and must be reflected in every caller.
- **Divergence (documented, intentional): the C `iunlock` returns `void`.** The Rust signature returns `bool`. Callers that previously relied on `iunlock` being infallible now have a status to check. The second pass should note this at each call site rather than discarding the result with `let _ =`.
- **Divergence: panic behavior.** If C aborts on an inconsistent lock state, the Rust side must not; it returns `false` and leaves the reaction to the adapter.
- **[confirm]** whether the C reference-count field is `int` (signed) or an unsigned type. If C is unsigned, `< 1` collapses to `== 0` and the negative-input cases in §6 become unreachable from real callers, though the Rust function must still handle them per its signature.

## 6. Edge cases to check

1. `inode == None`: returns `false`; call counters for all three closures are zero. Use closures that increment counters or `panic!` to prove non-invocation.
2. `holding` returns `false`: returns `false`; `references` and `unlock` call counts are zero.
3. `references` returns `0`: returns `false`; `unlock` not called.
4. `references` returns `-1` and `i32::MIN`: both return `false`; `unlock` not called. This pair is the signedness guard — an unsigned comparison would pass `i32::MIN` through as a huge positive value.
5. `references` returns `1`: returns `true`; `unlock` called exactly once.
6. `references` returns `i32::MAX`: returns `true`; `unlock` called exactly once.
7. Token identity: all three closures receive the same `T` value. Assert on captured values, not just counts.
8. `references` invoked exactly once even though the value is used in a comparison — matters for volatile-backed adapters.
9. No trap in a debug build with overflow checks on: confirm no arithmetic is elided into a checked op.
10. `T` instantiated with both a `Copy` newtype over a raw pointer and with a plain `u32`, to confirm no hidden reliance on pointer semantics.

## 7. Typed skeleton (body for the second pass)

```rust
/// Rust translation of the xv6 `iunlock` contract.
///
/// # Contract
/// - `inode`: borrowed, non-owning inode token. `None` means the C `NULL` case.
/// - `holding`: adapter-supplied lock-state query. Called at most once.
/// - `references`: adapter-supplied signed reference-count load. Called at most
///   once, and only when `holding` returned `true`.
/// - `unlock`: adapter-supplied unlock action. Called at most once, and only
///   on the success path.
///
/// The generated function performs no allocation, no dereference of `T`, no
/// pointer validation, and no arithmetic. It does not panic on any input.
pub fn iunlock<T: Copy>(
    inode: Option<T>,
    holding: impl FnOnce(T) -> bool,
    references: impl FnOnce(T) -> i32,
    unlock: impl FnOnce(T),
) -> bool {
    // 1. Null gate: return false without touching any closure.
    // 2. Holding gate: call `holding` once; false -> return false.
    // 3. Count read: call `references` once, bind to a local i32.
    // 4. Signed test: count < 1 -> return false, `unlock` not called.
    // 5. Success: call `unlock` once, return true.
    unimplemented!()
}
```

## 8. Open questions for the second pass

- Is the C reference-count field signed? (§5)
- Does C panic inside `iunlock` or in a helper? (§4)
- Do existing C callers ignore the failure mode this signature introduces? (§5)
- Does the adapter need to distinguish "not held" from "count < 1" for logging? The current `bool` collapses both; a richer error type would change the signature and needs an explicit decision.
