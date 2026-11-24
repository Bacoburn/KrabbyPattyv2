#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
#[kani::unwind(11)]
fn verify() {
    let bytes: [u8; 9] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= bytes.len());
    let mut expected = (1..=8).contains(&len);
    for &byte in &bytes[..len] {
        expected &= byte.is_ascii_alphanumeric() || byte == b'-';
    }
    assert_eq!(candidate::valid_label(&bytes[..len]), expected);
}
