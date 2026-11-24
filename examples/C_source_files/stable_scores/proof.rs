#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

use std::cmp::Ordering;

#[kani::proof]
fn verify() {
    let left: i32 = kani::any();
    let right: i32 = kani::any();
    let a: usize = kani::any();
    let b: usize = kani::any();
    let expected = if left > right || (left == right && a < b) {
        Ordering::Less
    } else if left < right || (left == right && a > b) {
        Ordering::Greater
    } else {
        Ordering::Equal
    };
    assert_eq!(candidate::score_order(left, a, right, b), expected);
}
