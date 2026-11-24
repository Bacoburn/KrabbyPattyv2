#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: f64 = kani::any();
    let expected = (-1e100..=1e100).contains(&value);
    assert_eq!(candidate::valid_sample(value), expected);
}
