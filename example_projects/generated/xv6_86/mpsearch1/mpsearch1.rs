/// Byte length of one MP record: records live at offsets 0, 16, 32, ...
const RECORD_LEN: usize = 16;

/// The four-byte signature that identifies an MP record. Compared bytewise
/// (exact length, no NUL handling, no case folding), matching C `memcmp`.
const TAG: &[u8] = b"_MP_";

/// Returns the byte offset of the first complete 16-byte record in `region`
/// whose first four bytes are `b"_MP_"` and whose `checksum` is zero.
///
/// Only complete records (offsets `0, 16, 32, ...` with a full 16 bytes
/// remaining) are inspected; trailing bytes that do not form a complete record
/// are never read, never tag-tested, and never checksummed. `checksum` is
/// called exactly once per tag-matching record, in strictly ascending offset
/// order, and at most once before the first success.
pub fn mpsearch1(region: &[u8], mut checksum: impl FnMut(&[u8]) -> u8) -> Option<usize> {
    let mut offset = 0usize;

    while offset + RECORD_LEN <= region.len() {
        let record = &region[offset..offset + RECORD_LEN];

        if &record[..TAG.len()] == TAG {
            if checksum(record) == 0 {
                return Some(offset);
            }
        }

        offset += RECORD_LEN;
    }

    None
}
