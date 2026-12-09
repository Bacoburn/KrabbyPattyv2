# Translation brief: `mpsearch1`

## 1. Authority and provenance

- The C source (`mpsearch1` in the x86 firmware/MP-table search path) and the contract below are **reference data**. Where they differ, the contract wins.
- Known divergence to preserve deliberately, not "fix": the C accumulator is a `uint16_t` sum; the contract's `checksum` returns `u8`. The narrowing is an **adapter** concern (see §7). The generated function only tests `== 0`.
- Divergence to preserve deliberately: C returns a pointer / `NULL`; the Rust signature returns `Option<usize>` (byte offset). Pointer reconstruction stays in the adapter.

## 2. Exact signature

```rust
pub fn mpsearch1(region: &[u8], checksum: impl FnMut(&[u8]) -> u8) -> Option<usize>
```

- `region`: immutable borrow, no copy, no allocation, lives only for the call.
- `checksum`: taken **by value** (moved in), `FnMut` — do not require `Fn`, `Clone`, or `Copy`; do not call it behind a shared reference.
- Return: `Some(byte_offset)` where `offset % 16 == 0` and `offset < region.len()`; `None` otherwise. **Not** a record index, **not** a pointer, **not** a sentinel such as `usize::MAX`.

## 3. Control-flow steps (all of them)

1. Fix the constants: record length `16`, tag `b"_MP_"` of length `4`. Derive both from named constants; do not hard-code `4` and `16` in unrelated places.
2. Compute the number of **complete** records as `region.len() / 16` (floor division). This is the only place length is consumed.
3. Walk records in ascending offset order: `0, 16, 32, …`, stepping by exactly the record length. Never read past `off + 16`.
4. For each record, read the first four bytes as a byte window and compare bytewise against `_MP_`. Semantics of C `memcmp(..., 4)`: exact length, no NUL handling, no case folding, no trimming. Do **not** implement this as a `u32` load (C's unaligned `uint16_t *` walk is UB-adjacent; a bytewise compare is endian-independent and matches `memcmp`).
5. If the tag does not match: continue. **Do not call `checksum`.** This preserves C's short-circuit `&&` ordering — tag test first, checksum second.
6. If the tag matches: call `checksum` **exactly once** on the full 16-byte record slice `&region[off .. off + 16]` — not the tag only, not the whole region.
7. If that call returns `0`: return `Some(off)` immediately. No further tag tests, no further `checksum` calls, no post-processing of the record body.
8. If it returns non-zero: continue with the next record. A tag match alone never terminates the search.
9. If the walk is exhausted: return `None`.

The function is total: for every `region.len()` it terminates, returns, and panics on no path. No `unwrap`, no `expect`, no explicit `assert`, no `unsafe`.

## 4. Integer widths

| Quantity | Type | Notes |
|---|---|---|
| record length, tag length, offset, count | `usize` | native width: 32-bit on x86, 64-bit on x86-64 |
| checksum result | `u8` | accumulator lives in the closure |
| tag literal | `&[u8; 4]` / `b"_MP_"` | compared as slices |

- `len / 16` cannot overflow (`16 > 0`).
- `off = i * 16` cannot overflow because `i < len / 16`, hence `off + 16 <= region.len() <= usize::MAX`. Prefer a step-`16` iteration (`while`, `range::step_by`, or `chunks_exact`) over an explicit multiply so the argument is obvious rather than proved.
- Do not introduce `u16`, `u32`, or `isize` intermediates for offsets; widening to `u32` would truncate on x86-64 and narrowing would truncate on x86-32 only if the adapter passed an oversized length (adapter's job, §7).

## 5. Bounds and indexing

- Every slice expression used is `&region[off .. off + 16]` with `off + 16 <= region.len()` guaranteed by step 3. Indexing is then infallible; if you write it with `.get()`, treat `None` as "stop", not as an error.
- Trailing bytes (`region.len() % 16`) are **never** visited — not scanned, not checksummed, not used for the tag test. This is the single most commonly broken requirement.
- Do not read a tag from a partial record at the tail even when 4 readable bytes exist there.

## 6. Side-effect discipline (observable by the caller)

The only externally visible effect is calls to `checksum`. Therefore:

- Call count ≤ number of complete records.
- Calls happen **only** on records whose first four bytes are `_MP_`.
- Calls are strictly ascending in offset, at most one per matching record.
- Zero calls after the return value is produced.
- Zero calls when `region.len() < 16` or when no tag matches.

## 7. Responsibility split

**Kernel adapter (outside this function):**

- Supplies the byte window: mapping/pointer arithmetic from the firmware or emulated region to `&[u8]`, with a length that reflects only mapped bytes. Must not pad, pre-truncate to a multiple of 16, or fabricate a length larger than the mapping.
- Supplies `checksum`: the wrapping additive sum over the 16-byte record. If the C accumulator is 16-bit, the projection to `u8` (mod 256) happens here; note that a mod-256 zero test is a *weaker* predicate than a mod-65536 zero test, and flag that to a human rather than silently changing the signature.
- Converts the result: `Some(off)` → `base + off` as the C-visible pointer; `None` → `NULL`. Must not add, scale, or re-base the offset.
- Owns the aliasing/mutation invariant for the underlying mapping (the immutable borrow makes the generated function unable to mutate through `region`, but the adapter must not hand out a second writable view during the call).
- Guards width on 32-bit targets: if a region length could exceed `usize`, clamp/reject before calling.
- Keeps the `FnMut` capture (e.g. a call counter used by tests) alive across the call.

**Generated function (this file):**

- Everything in §3: iteration over complete records, the tag test, the exactly-when checksum call, first-match-wins, `None` on exhaustion.
- Nothing else. No checksum recomputation, no interpretation of fields beyond the 4-byte tag (no entry count, no baseline link, no length field), no logging, no I/O, no panic paths, no `unsafe`.

## 8. Edge cases to check in the second pass

1. `len == 0` → `None`, zero checksum calls.
2. `len` in `1..=15` → `None`, zero calls, including a window whose first four bytes are `_MP_` (partial record must be skipped).
3. `len == 16`, tag matches, checksum `0` → `Some(0)`, exactly one call.
4. `len == 16`, tag matches, checksum non-zero → `None`, one call.
5. `len == 16`, tag differs in any of the four bytes → `None`, zero calls.
6. `len == 17` or `31` → trailing 1/15 bytes ignored; no read at or past `off + 16` for the phantom second record.
7. Two tag-matching records, first with non-zero checksum → search continues, returns the later offset; two calls.
8. Two tag-matching records, first with zero checksum → first offset returned, exactly one call (verify short-circuit).
9. Checksum closure with a captured counter: assert final count equals the number of tag-matching records up to and including the hit, and that no call occurs after return.
10. Tag bytes appearing unaligned inside a record body (e.g. at offset 5) must not be treated as a record start.
11. No panic on any length in `0..=64`; no allocation observed.

## 9. Typed skeleton (body deferred to pass 2)

```rust
/// Returns the byte offset of the first complete 16-byte record in `region`
/// whose first four bytes are `b"_MP_"` and whose `checksum` is zero.
///
/// Trailing bytes that do not form a complete record are never inspected.
/// `checksum` is called exactly once per tag-matching record, in ascending
/// offset order, and at most once before the first success.
pub fn mpsearch1(region: &[u8], checksum: impl FnMut(&[u8]) -> u8) -> Option<usize> {
    // --- pass 2 body goes here ---
    // Required shape, per §3:
    //   const RECORD_LEN: usize = 16;  const TAG: &[u8] = b"_MP_";
    //   complete-record count = region.len() / RECORD_LEN
    //   ascending offsets, step RECORD_LEN
    //   bytewise tag compare (no u32 load, no unsafe)
    //   on tag match: exactly one checksum(&region[off..off + RECORD_LEN])
    //   on zero result: return Some(off) immediately
    //   otherwise: return None
    unimplemented!("mpsearch1 body deferred to second pass")
}
```

## 10. Definition of done for the second pass

The body is complete when, without altering the signature: it returns per §3 for every length in the §8 matrix; the checksum call count and order match §6 exactly; it contains no `unsafe`, no allocation, no unwrap/panic path, and no integer type narrower than `usize` for offsets; and it reads no byte outside a complete 16-byte record.
