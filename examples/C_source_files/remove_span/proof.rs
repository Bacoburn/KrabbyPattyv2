#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let len: usize = kani::any();
    let start: usize = kani::any();
    let count: usize = kani::any();
    let actual = candidate::span_end(len, start, count);
    if start <= len && count <= len - start {
        assert_eq!(actual, Some(start + count));
    } else {
        assert_eq!(actual, None);
    }
}
