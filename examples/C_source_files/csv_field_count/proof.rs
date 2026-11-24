#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let state: u8 = kani::any();
    let byte: u8 = kani::any();
    kani::assume(byte != b'\n');
    let expected = match (state, byte) {
        (2, b'"') => Some((3, false)),
        (2, _) => Some((2, false)),
        (0 | 1 | 3, b',') => Some((0, true)),
        (0 | 3, b'"') => Some((2, false)),
        (1, b'"') => None,
        (0 | 1, _) => Some((1, false)),
        _ => None,
    };
    assert_eq!(candidate::csv_step(state, byte), expected);
}
