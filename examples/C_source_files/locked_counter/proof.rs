#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let before: u32 = kani::any();
    kani::assume(before < 2000);
    let mut total = before;
    candidate::increment_one(&mut total);
    assert_eq!(total, before + 1);
}
