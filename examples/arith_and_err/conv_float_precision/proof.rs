#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(value),
        (-99..=99, 1) => Some(16_777_217 + 2 * value.abs()),
        _ => None,
    };
    assert_eq!(candidate::conv_float_precision(value, mode), expected);
}
