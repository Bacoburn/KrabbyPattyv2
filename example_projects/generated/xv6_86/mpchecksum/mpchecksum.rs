// mpchecksum — sum of all unsigned bytes modulo 256, for the no_std xv6 kernel.
//
// Contract (frozen):
//   * pub fn mpchecksum(bytes: &[u8]) -> u8
//   * total: no failure mode, no allocation, no `unsafe`, no panics
//   * O(n) time, O(1) space, pure (no globals, statics, I/O, or locks)
//   * `bytes.len() == 0`  =>  0
//   * the slice IS the region: there is no length argument and no sentinel,
//     so the loop is length-driven and never stops at a 0x00 byte
//   * the kernel adapter owns pointer/length validation and any mutuality
//     suppression; this function performs pure reads only

/// Sum of all unsigned bytes modulo 256.
///
/// Arithmetic strategy: **Option B** — a single `u32` accumulator, with the
/// only truncation to the 8-bit result performed visibly at the return
/// (`acc as u8`). `(Σ b_i) mod 256` is invariant under intermediate widening,
/// so truncating once at the end yields exactly the value that C's per-step
/// `uint8_t` truncation produces, while keeping the inner loop free of
/// per-iteration overflow work.
///
/// Length width (§4.3): the loop bound is `usize`, not C's 32-bit signed
/// `int`. Negative C lengths are unrepresentable here and are normalized to an
/// empty slice by the adapter, which this function observes simply as
/// `bytes.is_empty()`; the fold uses `wrapping_add` on the accumulator so that
/// regions longer than `u32::MAX` bytes still fold correctly rather than
/// trapping or saturating in a debug/overflow-checks build.
pub fn mpchecksum(bytes: &[u8]) -> u8 {
    // STEP 1 — length is the sole loop bound; nothing here dereferences or
    // takes the address of anything when `bytes` is empty.
    let n: usize = bytes.len();

    // STEP 2 — additive identity for mod 256. Deliberately NOT seeded from
    // `bytes[0]`, so the empty case needs no length branch.
    let mut acc: u32 = 0;

    // STEP 3 + 4 — visit each byte exactly once, ascending index order,
    // folding under mod 2^32 (which is a refinement of mod 256). Bytes stay
    // `u8` throughout: no signed type, no sentinel logic.
    for &byte in bytes.iter() {
        acc = acc.wrapping_add(u32::from(byte));
    }

    // STEP 5 — the single truncation point: the low 8 bits. `n` is read only
    // to keep the loop bound explicit; the result needs no further masking.
    debug_assert_eq!(bytes.len(), n);

    // Return the accumulator already at exactly 8 bits.
    acc as u8
}
