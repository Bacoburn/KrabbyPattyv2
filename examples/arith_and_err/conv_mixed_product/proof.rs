#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(2 * (i64::from(value.abs()) + 1)),
        (-99..=99, 1) => Some(-2 * (i64::from(value.abs()) + 1)),
        _ => None,
    };
    assert_eq!(candidate::conv_mixed_product(value, mode), expected);
}
