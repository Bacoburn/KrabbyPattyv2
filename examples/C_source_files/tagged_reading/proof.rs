#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

use candidate::Reading;

#[kani::proof]
fn verify() {
    let tag: i32 = kani::any();
    let payload: Option<i32> = kani::any();
    let actual = candidate::decode_reading(tag, payload).map(|reading| match reading {
        Reading::Missing => (0, None),
        Reading::Temperature(value) => (1, Some(value)),
        Reading::Error(code) => (2, Some(code)),
    });
    let expected = if tag == 0 {
        Some((0, None))
    } else if tag == 1 || tag == 2 {
        payload.map(|value| (tag, Some(value)))
    } else {
        None
    };
    assert_eq!(actual, expected);
}
