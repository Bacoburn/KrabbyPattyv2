Expose this function at the root of the standalone Rust program.

```rust
pub fn claim_square(
    next: &std::sync::atomic::AtomicUsize,
    count: usize,
) -> Option<(usize, usize)>
```

Use one atomic `fetch_add(1, Ordering::Relaxed)` to claim the previous
counter value as an index. Return `Some((index, index * index))` when
`index < count`, and return `None` after the work is exhausted. Every
call advances the counter, including calls that return `None`.

Start the counter at zero and have each of the three workers call
`claim_square` until it returns `None`. Each worker returns its own
results. Join the workers and print the squares in index order. Accept
counts from 0 through 32 and print `invalid` for rejected input.

The proof exercises individual calls for every supported count and every
counter value from zero through `count + 2`. Use the same function in the
workers and in the proof. The verifier supplies the proof harness.
