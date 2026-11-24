Expose the following Rust interface and use it in the standalone program.

```rust
pub fn invoice_total(quantity: u64, unit_cents: u64) -> Option<u64>
```

Return the product in cents if it fits in u64 and None when it overflows.
Use this helper for the result of parsing the quantity and price before
formatting.
