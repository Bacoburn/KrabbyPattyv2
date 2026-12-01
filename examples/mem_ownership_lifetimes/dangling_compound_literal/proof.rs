#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(value - 1),
        (-99..=99, 1) => Some(value + 4),
        _ => None,
    };
    assert_eq!(candidate::dangling_compound_literal(value, mode), expected);
}
