#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some((6 * value) / (value.abs() + 1)),
        _ => None,
    };
    assert_eq!(candidate::div_zero_normalize(value, mode), expected);
}
