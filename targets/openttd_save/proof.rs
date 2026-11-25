#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let bytes: [u8; 8] = kani::any();
    let result = candidate::scan(&bytes);
    let known_tag = bytes[0..4] == [b'O', b'T', b'T', b'N']
        || bytes[0..4] == [b'O', b'T', b'T', b'D']
        || bytes[0..4] == [b'O', b'T', b'T', b'Z']
        || bytes[0..4] == [b'O', b'T', b'T', b'X'];
    if !known_tag {
        assert!(
            matches!(result, Err(candidate::ScanError::BadTag)),
            "an unrecognized container tag must be rejected"
        );
    }
}
