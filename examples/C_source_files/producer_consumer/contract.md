Expose the following Rust interface and use it in the standalone program.

```rust
pub fn next_item(sent: usize, count: usize) -> Option<usize>
```

Return the next one-based item when sent is less than count, otherwise
return None. The producer calls this function with the number of items
already sent and passes each returned item through the bounded FIFO. The
proof covers the item sequence and exhaustion separately from thread
scheduling.
