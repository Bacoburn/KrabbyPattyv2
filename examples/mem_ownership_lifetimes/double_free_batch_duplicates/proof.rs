#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(2 * value + 1),
        (-99..=99, 1) => Some(2 * value),
        _ => None,
    };
    assert_eq!(candidate::double_free_batch_duplicates(value, mode), expected);
}
