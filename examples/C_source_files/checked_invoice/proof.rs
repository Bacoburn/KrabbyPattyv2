#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let quantity: u64 = kani::any();
    let unit_cents: u64 = kani::any();
    assert_eq!(
        candidate::invoice_total(quantity, unit_cents),
        quantity.checked_mul(unit_cents)
    );
}
