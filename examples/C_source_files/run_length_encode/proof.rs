#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let previous: u8 = kani::any();
    let current: u8 = kani::any();
    let count: u8 = kani::any();
    let expected = match count {
        0 => false,
        255 => true,
        _ => current != previous,
    };
    assert_eq!(candidate::run_break(previous, current, count), expected);
}
