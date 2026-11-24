Expose the following Rust interface and use it in the standalone program.

```rust
pub fn valid_label(bytes: &[u8]) -> bool
```

Check the first line after removing its terminating LF. Accept one through
eight bytes consisting only of ASCII letters, digits, or hyphens. Call the
function before echoing the label. The harness checks every byte pattern
for lengths 0 through 9.
