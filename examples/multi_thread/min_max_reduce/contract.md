# Min/max reduction

Expose `pub fn compute(input: u8) -> Vec<i64>` at crate root. Accept input 0
through 8 in the CLI. Print the minimum followed by the maximum, separated
by a space and followed by a newline. Print a blank line for input 0 or
`invalid` and a newline for rejected input.

Implement `compute` in this order.

1. Spawn exactly two workers inside `compute` through the imported
   `thread::spawn`. Spawn both unconditionally for valid inputs, even for
   0 and 1. The test build uses `crate::runtime::thread` and the ordinary
   build uses `std::thread`.
2. Give worker 0 the even indices and worker 1 the odd indices below
   `input`. Each computes `5 - 2 * i64::from(index)` for its indices and
   returns `Option<(i64, i64)>` with its minimum and maximum. An empty shard
   returns `None` from the worker closure.
3. Join both workers and merge the returned extrema. Skip absent shards.
   After both joins, return `vec![]` if both shards were empty or
   `vec![minimum, maximum]` otherwise.

The shape of the spawn and join code inside `compute` is:

```rust
let mut workers = Vec::new();
for id in 0u8..2 {
    workers.push(thread::spawn(move || reduce_shard(input, id)));
}
let mut extrema = None;
for worker in workers {
    extrema = merge_extrema(extrema, worker.join().unwrap());
}
```

Implement the shard and merge helpers using the steps above. Keep the empty
result decision after the join loop. The harness checks `[]` for 0,
`[5, 5]` for 1, and `[1, 5]` for 3, and counts two modeled workers for
each of those inputs.
