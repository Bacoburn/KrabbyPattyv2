#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicUsize, Ordering};

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let count: usize = kani::any();
    kani::assume(count <= 32);
    let index: usize = kani::any();
    // Each of the three workers can claim one exhausted slot before it stops.
    kani::assume(index <= count + 2);

    let next = AtomicUsize::new(index);
    let claim = candidate::claim_square(&next, count);
    assert!(
        next.load(Ordering::Relaxed) == index + 1,
        "a claim must advance the counter once"
    );
    if index < count {
        assert!(
            claim == Some((index, index * index)),
            "a claim must return its original index and square"
        );
    } else {
        assert!(claim.is_none(), "an exhausted claim must return None");
    }
}
