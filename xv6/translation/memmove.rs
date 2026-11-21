//! Overlap-aware byte copying for xv6.

#[inline]
pub(crate) fn for_each_copy_offset(dst: usize, src: usize, len: usize, mut copy: impl FnMut(usize)) {
    if src < dst && dst - src < len {
        for i in (0..len).rev() {
            copy(i);
        }
    } else {
        for i in 0..len {
            copy(i);
        }
    }
}

/// Copy `len` bytes within one buffer, permitting overlap.
/// Returns the destination offset. Both ranges must fit in the buffer.
pub fn memmove(buf: &mut [u8], dst: usize, src: usize, len: usize) -> usize {
    assert!(src <= buf.len() && len <= buf.len() - src);
    assert!(dst <= buf.len() && len <= buf.len() - dst);
    for_each_copy_offset(dst, src, len, |i| buf[dst + i] = buf[src + i]);
    dst
}
