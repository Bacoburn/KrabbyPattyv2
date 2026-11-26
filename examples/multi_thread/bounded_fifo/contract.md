# Bounded FIFO

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Spawn a producer and consumer. Share a state with a `Mutex<VecDeque<i64>>`
and two distinct `Condvar` fields for readable and writable. The producer
pushes 1 through input, waiting while the queue has two items. The consumer
pops exactly input items, waiting while the queue is empty. Each condition
variable's `wait(guard).unwrap()` returns a new queue guard. Recheck the
queue predicate in a loop after waking. Signal readable after each push and
writable after each pop. Join both workers and return the consumer's items
in FIFO order.

For stdout, convert the returned integers with `ToString::to_string`,
join them with one space, and print one newline. The zero-item result prints
an empty line.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
