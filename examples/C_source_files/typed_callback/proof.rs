#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
#[kani::unwind(8)]
fn verify() {
    let kind: u8 = kani::any();
    let value: i32 = kani::any();
    let command = match kind {
        0 => "scale",
        1 => "clamp",
        _ => "other",
    };
    let expected = match kind {
        0 => Some(i64::from(value) * 2),
        1 => Some(i64::from(value.clamp(0, 100))),
        _ => None,
    };
    assert_eq!(candidate::apply_transform(command, value), expected);
}
