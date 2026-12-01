#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0 | 1) => Some(10 + value.abs() % 90),
        _ => None,
    };
    assert_eq!(candidate::str_parse_fixed_digits(value, mode), expected);
}
