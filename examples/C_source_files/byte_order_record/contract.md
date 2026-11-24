Expose the following Rust interface and use it in the standalone program.

```rust
pub fn decode_header(bytes: &[u8]) -> Option<(u16, u32)>
```

Decode the first six bytes as a big-endian category and little-endian
sequence. Return None on a short header. Ignore extra input. Use the
helper on the bytes read from stdin.
