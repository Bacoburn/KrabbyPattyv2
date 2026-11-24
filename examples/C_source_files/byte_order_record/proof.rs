#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let bytes: [u8; 7] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= bytes.len());
    let expected = if len >= 6 {
        Some((
            u16::from_be_bytes([bytes[0], bytes[1]]),
            u32::from_le_bytes([bytes[2], bytes[3], bytes[4], bytes[5]]),
        ))
    } else {
        None
    };
    assert_eq!(candidate::decode_header(&bytes[..len]), expected);
}
