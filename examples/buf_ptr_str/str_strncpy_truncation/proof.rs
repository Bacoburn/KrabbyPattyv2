#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(value + 2),
        (-99..=99, 1) => Some(value + 3),
        _ => None,
    };
    assert_eq!(candidate::str_strncpy_truncation(value, mode), expected);
}
