#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0 | 1) => Some(value + 13),
        _ => None,
    };
    assert_eq!(candidate::double_free_fallthrough(value, mode), expected);
}
