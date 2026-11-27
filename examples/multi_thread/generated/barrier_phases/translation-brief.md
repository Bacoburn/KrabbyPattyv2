## Rust interface
`pub fn compute(input: u8) -> Vec<i64>` is the public API. The CLI calls this for inputs `0..=8`. Workers contribute `input + id` and observe the total.

## Observable behavior
**Input:** Integer from stdin, 0 to 8.
**Success:** Exits 0, prints two space-separated `i64` values on stdout (worker 0’s total, then worker 1’s total).
**Input Rejection:** If input is missing or out of range `0..=8`, prints "invalid" to stdout and exits 0.
**Error:** Internal failures (e.g., allocation) typically panic or exit non-zero, though the C code uses explicit error handling for barrier/thread creation.

## Implementation
Map the C `atomic_int total` and `pthread_barrier_t` to a single `Mutex<(i64, u8)>`. Worker count is 2. Each worker holds ownership of its index `id` (0 or 1). The mutex protects both the `total` accumulator and the `arrival_count`. Workers lock, add `input + id`, increment count, and wait on a `Condvar::wait()` loop while `count < 2`. Upon second arrival, update state to signal condition and wake all. Use `std::thread::spawn` for workers and `.join()` sequentially or concurrently to preserve output order by index. Store results in a thread-local or channel per worker ID to ensure correct ordering.

## Boundary cases
*   **Empty/Invalid Input:** CLI must parse safely; reject non-numeric or out-of-range values with "invalid" and exit 0.
*   **Zero Input:** Valid; workers add 0 and 1. Total is 1.
*   **Thread Exit Errors:** If `spawn` fails, the function should propagate the error (likely panic) rather than returning invalid data, differing from C’s silent failure path.
*   **Race Conditions:** Ensure the barrier simulation guarantees both workers have updated totals before either observes them. The mutex condition variable loop prevents premature release.
