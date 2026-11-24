#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let bits: u64 = kani::any();
    let id: i32 = kani::any();
    let add: bool = kani::any();
    let actual = candidate::update_flags(bits, id, add);
    if (0..64).contains(&id) {
        let mask = 1_u64 << id;
        let expected = (bits & !mask) | if add { mask } else { 0 };
        assert_eq!(actual, Some(expected));
    } else {
        assert_eq!(actual, None);
    }
}
