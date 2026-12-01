#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(value + 2),
        _ => None,
    };
    assert_eq!(
        candidate::uninit_empty_loop(value, mode),
        expected,
        "mode 0 with value in -99..=99 returns Some(value + 2). All other inputs return None"
    );
}
