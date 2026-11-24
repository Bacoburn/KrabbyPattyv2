#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
#[kani::unwind(10)]
fn verify() {
    let bytes: [u8; 8] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= bytes.len());
    let body = &bytes[..len];
    let mut lines = usize::from(len != 0 && body[len - 1] != b'\n');
    for &byte in body {
        lines += usize::from(byte == b'\n');
    }
    assert_eq!(candidate::line_stats(body), (len, lines));
}
