Expose the following Rust interface and use it in the standalone program.

```rust
pub fn valid_sample(value: f64) -> bool
```

Return true precisely for finite values with magnitude at most 1e100. Call
this helper for each parsed value before adding it to the mean. Parsing
and floating-point accumulation are separate.
