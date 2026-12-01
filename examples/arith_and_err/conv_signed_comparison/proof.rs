#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(i32::from(value.abs() < 10)),
        (-99..=99, 1) => Some(1),
        _ => None,
    };
    assert_eq!(candidate::conv_signed_comparison(value, mode), expected);
}
