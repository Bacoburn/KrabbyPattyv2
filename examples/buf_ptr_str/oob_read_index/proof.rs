#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(3 + 4 * (value.abs() % 5)),
        _ => None,
    };
    assert_eq!(candidate::oob_read_index(value, mode), expected);
}
