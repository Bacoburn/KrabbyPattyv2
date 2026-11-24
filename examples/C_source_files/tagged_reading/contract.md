Expose the following Rust interface and use it in the standalone program.

```rust
pub enum Reading { Missing, Temperature(i32), Error(i32) }
pub fn decode_reading(tag: i32, payload: Option<i32>) -> Option<Reading>
```

Decode tag 0 as Missing, ignoring its payload. Tags 1 and 2 require a
payload and produce Temperature and Error respectively. Return None for an
unknown tag or missing required payload. Use the enum to format the
reading.
