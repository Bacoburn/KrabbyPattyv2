#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let lead: u8 = kani::any();
    let next: u8 = kani::any();
    let valid = match lead {
        0xe0 => (0xa0..=0xbf).contains(&next),
        0xed => (0x80..=0x9f).contains(&next),
        0xf0 => (0x90..=0xbf).contains(&next),
        0xf4 => (0x80..=0x8f).contains(&next),
        0xc2..=0xdf | 0xe1..=0xec | 0xee..=0xef | 0xf1..=0xf3 => (0x80..=0xbf).contains(&next),
        _ => false,
    };
    assert_eq!(candidate::valid_second_byte(lead, next), valid);
}
