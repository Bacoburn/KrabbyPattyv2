#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(3),
        (-99..=99, 1) => Some(4),
        _ => None,
    };
    assert_eq!(candidate::str_exact_fill(value, mode), expected);
}
