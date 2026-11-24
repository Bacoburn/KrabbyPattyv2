Expose the following Rust interface and use it in the standalone program.

```rust
pub fn parse_tag(line: &[u8]) -> Option<Vec<u8>>
```

Take the line with its LF removed. Accept tag= followed by 1 through 16
printable ASCII bytes (32 through 126). Return an owned copy of the value
or None for invalid input. Call this helper before printing the result.
