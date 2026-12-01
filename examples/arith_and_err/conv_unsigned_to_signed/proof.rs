#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(value.abs()),
        _ => None,
    };
    assert_eq!(candidate::conv_unsigned_to_signed(value, mode), expected);
}
