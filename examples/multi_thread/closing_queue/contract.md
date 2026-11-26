# Closing queue

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Share one `sync::Arc<Shared>` between the producer and consumer. Put the
mutex and condition variable in separate fields of `Shared`. Keep both the
FIFO and its closed flag inside the mutex.

```rust
struct Queue {
    items: std::collections::VecDeque<i64>,
    closed: bool,
}

struct Shared {
    queue: sync::Mutex<Queue>,
    changed: sync::Condvar,
}
```

The producer pushes 1 through input and calls `shared.changed.notify_one()`
after each push. After its last push, it sets the closed flag under the
mutex and notifies again, including when input is zero. The consumer locks
`shared.queue` and updates its guard with
`guard = shared.changed.wait(guard).unwrap()` while the FIFO is empty and
open. It drains queued items after closure and returns only once the FIFO
is both empty and closed. Join both workers and return the consumer's
`vec![count, sum]`.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
