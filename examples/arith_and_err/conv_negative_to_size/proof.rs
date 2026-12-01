#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(value.abs() as usize),
        _ => None,
    };
    assert_eq!(candidate::conv_negative_to_size(value, mode), expected);
}
