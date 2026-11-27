## Rust interface
`pub fn compute(input: u8) -> Vec<i64>` is the exposed function. It accepts `input` in range 0–8, corresponding to CLI arguments. Workers (threads) claim indices `[0, input)` from a shared cursor under a mutex and return squares. The main logic invokes this function for valid inputs.

## Observable behavior
**Input:** Reads an integer `n` from `stdin` via `%2d`. Valid range: 0–8.
**Success:** Prints space-separated squares of `0..n` to `stdout`, ending with a newline. Exit status 0.
**Input Rejection:** If input is not a valid integer or outside 0–8, prints "invalid" to `stdout` and exits with status 0.
**Errors:** Worker creation/thread joining failures cause "worker failed" to `stderr` and exit with status non-zero (`EXIT_FAILURE`).

## Implementation
Map C’s `pthread_mutex_t` and spin-lock logic to Rust’s `std::sync::Mutex` or `std::sync::Arc<std::sync::Mutex>`. Use `std::thread::spawn` for 3 workers. Share a cursor (e.g., `AtomicUsize`) protected by the mutex, or use `Mutex<Vec<bool>>`/`Mutex<Range>`. Since work is small, `Mutex` overhead is acceptable. Workers loop: lock, check if `next < input`, increment `next` atomically within lock scope, unlock, then compute `index * index` (safe integer math). Collect results in a pre-allocated `Vec<i64>` of size `input` to preserve index order. Join all threads. For `input=0`, spawn 3 workers that immediately exit as `next == n`.

## Boundary cases
**Empty Input (`input=0`):** Workers must not panic; they should observe `next == n` immediately and exit. Result is empty `Vec`.
**Overflow:** `index * index` for max `index=7` fits in `i64`. No overflow risk for valid inputs.
**Truncated/Invalid Input:** Handled by parsing logic, resulting in "invalid" output.
**Concurrent Safety:** Ensure the shared cursor is correctly synchronized to prevent double-counting or skipping indices. Race conditions on mutex unlock must be avoided.
