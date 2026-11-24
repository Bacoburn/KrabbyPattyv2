#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
#[kani::unwind(7)]
fn verify() {
    let ids: [i32; 4] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= ids.len());
    let mut tracks = ids[..len].to_vec();
    let result = candidate::take_track(&mut tracks);
    let remaining = len.saturating_sub(1);
    assert_eq!(result, if len > 0 { Some(ids[remaining]) } else { None });
    assert_eq!(tracks.len(), remaining);
    for i in 0..remaining {
        assert_eq!(tracks[i], ids[i]);
    }
}
