#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
#[kani::unwind(24)]
fn verify() {
    let bytes: [u8; 21] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= bytes.len());
    let mut valid = (5..=20).contains(&len)
        && bytes[0] == b't'
        && bytes[1] == b'a'
        && bytes[2] == b'g'
        && bytes[3] == b'=';
    if len >= 4 {
        for &byte in &bytes[4..len] {
            valid &= (32..=126).contains(&byte);
        }
    }
    let actual = candidate::parse_tag(&bytes[..len]);
    assert_eq!(actual.is_some(), valid);
    if let Some(value) = actual {
        assert_eq!(value.len() + 4, len);
        for i in 0..value.len() {
            assert_eq!(value[i], bytes[i + 4]);
        }
    }
}
