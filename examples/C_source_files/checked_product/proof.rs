#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let a: i32 = kani::any();
    let b: i32 = kani::any();
    assert!(
        candidate::checked_product(a, b) == a.checked_mul(b),
        "the product must match checked_mul for every i32 pair"
    );
}
