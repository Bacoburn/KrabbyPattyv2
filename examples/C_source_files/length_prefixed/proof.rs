#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
#[kani::unwind(11)]
fn verify() {
    let bytes: [u8; 10] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= bytes.len());
    let size = usize::from(bytes[0]);
    let expected = if size <= 8 && len > size {
        let mut sum = 0;
        for i in 0..size {
            sum += u32::from(bytes[i + 1]);
        }
        Some((size, sum))
    } else {
        None
    };
    assert_eq!(candidate::frame_stats(&bytes[..len]), expected);
}
