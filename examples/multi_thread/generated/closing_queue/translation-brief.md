## Rust interface
`pub fn compute(input: u8) -> Vec<i64>` is the public entry. Valid inputs are `0..=8`. The producer and consumer threads are spawned within this function, sharing an `Arc<Shared>`.

## Observable behavior
**Input:** Reads a single integer from stdin in range `[0, 8]`. Invalid input prints "invalid" to stdout and exits with status `0`.
**Success:** Prints two integers separated by a space followed by a newline to stdout: the count of items produced (equal to input) and their sum. Exit status is `0`.
**Concurrency/Errors:** If thread creation or joining fails, it prints "worker failed" to stderr and exits with `EXIT_FAILURE`.

## Implementation
Map C’s manual lock/unlock to `std::sync::Mutex` guarding a `Queue` struct containing `VecDeque<i64>` and `closed: bool`. Use `std::sync::Condvar` for signaling. Spawn exactly 2 workers (producer/consumer). The producer iterates `1..=input`, pushing to the queue, notifying once per push, then setting `closed=true` and notifying. The consumer waits on the condvar while the queue is empty and not closed. It drains remaining items after closure. Output order matches C: join both threads, then return `[count, sum]`.

## Boundary cases
**Input 0:** Producer immediately closes queue; consumer must handle empty start correctly without blocking forever. Expected output: `0 0`.
**Overflow:** Sum of `1..=8` is 36, fitting in `i64` easily, so no overflow occurs.
**Truncated/Invalid Input:** Handled by parsing check; prints "invalid" and exits cleanly with status `0`, not failure.
