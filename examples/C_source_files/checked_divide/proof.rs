#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let a: i32 = kani::any();
    let b: i32 = kani::any();
    let expected = match (a.checked_div(b), a.checked_rem(b)) {
        (Some(q), Some(r)) => Some((q, r)),
        _ => None,
    };
    assert!(
        candidate::checked_div_rem(a, b) == expected,
        "quotient and remainder must match checked_div and checked_rem"
    );
}
