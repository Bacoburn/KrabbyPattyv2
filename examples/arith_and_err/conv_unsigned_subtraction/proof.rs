#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(i64::from(value.abs())),
        (-99..=99, 1) => Some(-5),
        _ => None,
    };
    assert_eq!(candidate::conv_unsigned_subtraction(value, mode), expected);
}
