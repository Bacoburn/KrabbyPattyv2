Expose the following Rust interface and use it in the standalone program.

```rust
pub fn frame_stats(input: &[u8]) -> Option<(usize, u32)>
```

Read an unsigned length byte followed by exactly that many payload bytes,
up to eight. Return the payload length and sum, or None on an absent
length, an oversized frame, or truncation. Ignore trailing bytes. Call the
helper on the buffer filled from stdin.
