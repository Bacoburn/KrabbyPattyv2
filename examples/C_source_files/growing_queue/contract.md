Expose the following Rust interface and use it in the standalone program.

```rust
pub fn enqueue(queue: &mut Vec<i32>, value: i32) -> bool
```

Append value and return true when the queue contains fewer than 32
entries. At capacity return false and preserve the queue. Call this
function for each successfully parsed item. The proof checks lengths 0, 1, 31, and 32 with symbolic values.
