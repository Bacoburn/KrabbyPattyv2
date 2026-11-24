Expose the following Rust interface and use it in the standalone program.

```rust
pub fn run_break(previous: u8, current: u8, count: u8) -> bool
```

Return true when a pending run must be emitted before consuming the
current byte. A pending run has nonzero count. Emit it if the byte changes
or its length is 255. Call this helper for incoming bytes in the streaming
encoder.
