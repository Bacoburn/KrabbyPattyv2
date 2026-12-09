# Translation brief: `mpchecksum` (C → Rust)

Target: xv6 x86 kernel. Reference data: the C function and the contract below. This brief is the input for a second request that produces the implementation. **Do not implement here** — only the skeleton in §9.

---

## 0. Contract being satisfied

```
pub fn mpchecksum(bytes: &[u8]) -> u8
```

Returns the sum of all unsigned bytes modulo 256. Empty input returns zero. The slice is the complete region supplied by C (there is no separate length argument and no sentinel).

## 1. Signature, types, integer widths

| Item | Rust type | Notes |
|---|---|---|
| Parameter | `&[u8]` | borrowed, immutable, length-authoritative |
| Return | `u8` | exactly 8 bits; the only value width the caller sees |
| Element | `u8` | **unsigned**. No `i8`/`char`/`isize` interpretation anywhere |
| Index / length | `usize` | 64-bit on x86-64; C used `int n` (32-bit). See §4.3 |
| Accumulator | `u8` **or** `u32`, but one fixed choice | see §4.1 |

Rules:
- The public signature is frozen: same name, same visibility (`pub`), same parameter list, same return type. Pass 2 may not widen the return to `u32`, `usize`, or `i32` even if that would be more convenient in C terms.
- No generics, no `const` length, no `where` clauses, no `Option`/`Result`. The function is total.
- If the C translation needs a helper, it must be private (`fn`, not `pub`) and must not change the exported symbol's type.

## 2. Preconditions and invariants the generated function may assume

1. `bytes` is non-null-in-spirit but may legitimately be an empty slice whose pointer is dangling-but-aligned. The function must not dereference or take the address of anything when `bytes.is_empty()`.
2. All `bytes.len()` elements are initialized, readable kernel bytes. The function does **not** re-validate the range: the adapter has already done it (§7).
3. No `&mut [u8]`, no `UnsafeCell`, no interior mutability is reachable through this reference during the call. If xv6 can concurrently write this region (e.g. an mp configuration page touched by another CPU), mutuality is suppressed by the adapter (§7.4), not by the generated code.
4. No panic is permitted on any input, including the empty slice. This forbids plain `+` on `u8` (debug builds trap on overflow) and forbids slicing/indexing that could panic — prefer iterator-based access, or index with a provably in-range `usize`.
5. No allocation, no I/O, no `unwrap`/`expect` on fallible operations, no `unsafe` block in the generated function body.

## 3. Control-flow steps to encode

1. **Establish length.** Bind `let n: usize = bytes.len();`. This is the loop bound. There is no early exit, no `n <= 0` branch: `n == 0` falls out of the loop naturally and must yield `0`.
2. **Initialize the accumulator to the additive identity for mod-256**, i.e. `0u8` (or `0u32` if that is the chosen accumulator). Do not initialize from `bytes[0]` — that would break the empty case and require a length branch.
3. **Traverse exactly `n` elements, in ascending index order, visiting each byte exactly once.** Order is not semantically observable (addition mod 256 is commutative/associative), but a single left-to-right pass is required so that cost is O(n) and no overflow of a wider intermediate can hide a second bug.
4. **Fold each byte into the accumulator under mod-256 arithmetic** using the strategy fixed in §4.1. This is the only place arithmetic happens.
5. **Return the accumulator as `u8`.** If a wider accumulator was used, this is the single, explicit truncation point (`as u8`). If a `u8` accumulator was used, the value is already the correct width and must be returned without further masking.
6. **No post-condition work**: no length check after the loop, no checksum-of-the-checksum, no complement, no byte swap. (If the reference C applies a one's-complement or end-around carry, that belongs in a *different* function — `mpchecksum` is defined here as a plain sum mod 256, so do not import behavior from a similarly named helper.)

## 4. Arithmetic rules

### 4.1 Overflow strategy (choose one, record the choice in a comment)
- **Option A — `u8` accumulator with wrapping:** every fold is `u8::wrapping_add`. Matches the C statement-by-statement, because C's `sum += bytes[i]` on a `uint8_t` truncates on each assignment. Panics are impossible by construction.
- **Option B — `u32` accumulator, truncate once at return:** fold into `u32`, then `as u8`. Also correct, because `(Σ b_i) mod 256` is invariant under intermediate widening. Slightly cheaper than repeated `wrapping_add` in some codegens; the single `as u8` must be visibly the last arithmetic act.

Forbidden: bare `sum += b` where `sum: u8` (debug trap, and a latent overflow bug in release-with-overflow-checks builds); `u64`/`usize` accumulator that is never truncated to `u8` before return.

### 4.2 Signedness
C's promotion of `uint8_t` to `int` is invisible here: the only value ever observed is the low 8 bits. In Rust, do not convert bytes to any signed type. `bytes.iter()` yields `&u8`; keep it that way.

### 4.3 Width of the length
C's `int n` is 32-bit signed; Rust's `slice::len()` is `usize` (64-bit). Two consequences:
- A negative `n` in C made the loop body run zero times. That case cannot be expressed in Rust and must be eliminated by the adapter (§7.1) before the slice is built — the generated function treats "negative length" as "empty slice".
- Lengths above `u32::MAX` are representable in Rust and must still produce a correct mod-256 sum. Any accumulator that cannot hold `n * 255` without overflow must therefore use wrapping semantics (Option A) or be widened (Option B with `n` bounded by the adapter). State which option covers which length regime.

## 5. Bounds and ownership rules

- **Bounds:** the only indexing/bounds question is `0..n`, which is in range by the definition of a slice. Do not introduce a second length parameter, do not accept a `(ptr, len)` pair, do not use `get_unchecked`.
- **Ownership:** the function borrows. It must not store `bytes`, a sub-slice, or a pointer into it anywhere with `'static` or longer lifetime; no `Box`, no `Vec`, no `Cow`, no leaked reference, no `static mut` cache of the result.
- **Aliasing:** taking `&[u8]` from a kernel buffer that another CPU may write is a data race at the Rust level. The generated function is not responsible; it just documents that it performs pure reads. See §7.4.
- **Purity:** same input ⇒ same output; no globals, no statics, no RNG, no clock, no side effects. This is what allows the compiler to vectorize and what makes the empty case trivially correct.
- **`unsafe`:** none in the generated function. All pointer construction lives in the adapter.

## 6. C behavior that must be preserved (and what may change)

| C behavior | Preserve? | Rust obligation |
|---|---|---|
| Sum of unsigned bytes, mod 256 | yes | §4 |
| Empty region ⇒ `0` | yes | §3.2 |
| Length-driven loop, not sentinel-driven | yes | never stop at a `0x00` byte |
| Per-step truncation of a `uint8_t` accumulator | observable result equal, mechanism may differ | §4.1 |
| Signed `int n` with negative values | no (unrepresentable) | adapter maps to empty slice, §7.1 |
| Pointer arithmetic on `uint8_t *` | no | replaced by slice iteration |
| UB on out-of-range `n` | no | adapter bounds-checks, §7.1 |
| Return type exactly 8 bits | yes | §1 |

## 7. Edge cases to check (must appear in the second-pass test list)

1. `len == 0` → `0`. Both a zero-length slice from a non-null pointer and a `&[]` constant.
2. `len == 1`, byte `0x00` → `0`; byte `0xFF` → `0xFF` (identity check that no masking was applied twice).
3. `len == 2`: `[0xFF, 0x01]` → `0x00`; `[0xFF, 0xFF]` → `0xFE`. Confirms wrapping is intended and not saturating.
4. All-`0xFF` at lengths 3, 255, 256 — result must be `len mod 256` mapped into `u8` (`3`, `255`, `0`). Guards against an accumulator that silently saturates or that mis-masks at a power-of-two boundary.
5. A `0x00` byte at index 0 and interior positions — must not shorten the loop.
6. Length ≥ 256 with a wide accumulator (Option B): confirms the single final `as u8` truncation.
7. Length > `u32::MAX` (synthetic/large kernel mapping, or Option A): confirms the length width in §4.3 does not wrap.
8. Region that begins at a non-zero page offset (unaligned w.r.t. 4/8 bytes) — no alignment assumption; `u8` has alignment 1.
9. Read-only mapping and a mapping the calling CPU cannot write — the function must not require writability.
10. Called at ` raisefl`/interrupts-disabled and in the mp boot path before the scheduler exists — no allocation, no lock, no dependency on `panic` handler infrastructure beyond `todo!` never being reachable.
11. Result width check at the call site: assigning the return to a `u8` must not change the value, i.e. no sign extension into an `i32` at the `extern "C"` boundary.

## 8. Division of responsibility

**Kernel adapter owns (out of scope for the generated function):**
- 8.1 Turning the C arguments (`uint8_t *bytes, int n`, or whatever the reference uses) into `&[u8]`: converting a signed length to `usize`, clamping negative/absurd lengths to empty, and validating that `n` bytes starting at `bytes` are mapped and readable in the current address space. This is where the only `unsafe` lives (e.g. a checked `slice::from_raw_parts` after a range/map check).
- 8.2 Suppressing concurrent writers (interrupt state, lock, or the fact that the mp configuration region is `static const`) so the shared borrow is sound.
- 8.3 Symbol/export policy: `#[no_mangle]` + `extern "C"` wrapper if a C caller still calls this by name, plus the `unsafe extern "C"` shim that performs 8.1 and then calls the safe `mpchecksum`. The safe function itself stays `fn`, not `extern "C"`.
- 8.4 Module wiring, `#![no_std]`/core attributes, feature gates, and the C-vs-Rust differential test harness.

**Generated function owns:** everything in §3–§6 — the fold, the widths, the empty case, the absence of panics, the absence of `unsafe`.

---

## 9. Typed skeleton (body deferred to pass 2)

```rust
// ---------------------------------------------------------------------------
// mpchecksum: sum of all unsigned bytes modulo 256.
//
// Contract (frozen):
//   * total function: no failure mode, no allocation, no `unsafe`, no panics
//   * O(n) time, O(1) space, pure (no globals, no statics, no I/O)
//   * `bytes.len() == 0`  =>  returns 0
//   * the slice IS the region: there is no length argument and no sentinel
//   * the caller (kernel adapter) has already validated range, alignment and
//     the absence of concurrent writers; this function does not re-check
//
// Arithmetic strategy selected in pass 2 (pick exactly one, delete the other):
//   [ ] Option A: u8 accumulator, fold with `u8::wrapping_add`
//   [ ] Option B: u32 accumulator, single `as u8` truncation at return
// Forbidden in both: bare `+` on `u8`; unbounded accumulation never truncated.
// ---------------------------------------------------------------------------
pub fn mpchecksum(bytes: &[u8]) -> u8 {
    // STEP 1 — length is the sole loop bound (usize; C used a signed int,
    //          negative lengths are normalized to empty by the adapter).
    let _n: usize = bytes.len();

    // STEP 2 — additive identity for mod 256. Must NOT be seeded from bytes[0].
    // let _acc: /* u8 | u32 per the chosen strategy */ = 0;

    // STEP 3+4 — visit each byte exactly once, ascending; fold under mod 256.

    // STEP 5 — return as `u8`; this is the only truncation point for Option B.

    todo!("pass 2: implement mpchecksum per translation brief §3-§6")
}
```

**Pass-2 instructions:** fill the body only; keep the signature byte-identical; add a comment recording the chosen overflow strategy and the reasoning for §4.3; do not add `unsafe`, `#[no_mangle]`, allocation, or a second length parameter; deliver the §7 test list as executable checks.
