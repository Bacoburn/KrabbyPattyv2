#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(10 + 3 * (value.abs() % 2) + (value.abs() % 3)),
        _ => None,
    };
    assert_eq!(candidate::oob_grid_cell(value, mode), expected);
}
