#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let count: usize = kani::any();
    kani::assume(count <= 100);
    let sent: usize = kani::any();
    let value = candidate::next_item(sent, count);
    if sent < count {
        assert_eq!(value, Some(sent + 1));
    } else {
        assert_eq!(value, None);
    }
}
