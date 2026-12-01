#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(6 + 4 * (value.abs() % 3)),
        _ => None,
    };
    assert_eq!(candidate::oob_window_sum(value, mode), expected);
}
