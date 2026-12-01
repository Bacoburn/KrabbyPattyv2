#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some((value + 5) / 3),
        _ => None,
    };
    assert_eq!(candidate::div_zero_average(value, mode), expected);
}
