Expose the following Rust interface and use it in the standalone program.

```rust
pub fn apply_transform(command: &str, value: i32) -> Option<i64>
```

Scale returns twice the input as an i64 and clamp restricts it to 0
through 100. Other commands return None. Call the function after parsing
the command and integer. The proof covers all i32 values for scale, clamp,
and a representative unknown command.
