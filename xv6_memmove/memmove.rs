//! Buffer-relative translation of xv6's memmove.

/// Copy `len` bytes within one buffer, permitting overlap.
/// Returns the destination offset. Both ranges must fit in the buffer.
pub fn memmove(buf: &mut [u8], dst: usize, src: usize, len: usize) -> usize {
    buf.copy_within(src..src + len, dst);
    dst
}
