### Rust interface
Function `pub fn claim_square(next: &std::sync::atomic::AtomicUsize, count: usize) -> Option<(usize, usize)>`. Three workers call this function in a loop until it returns `None`. The main thread calls `claim_square` for proof verification with indices from 0 through `count + 2`.

### Observable behavior
Reads an integer from stdin (0–32). If input is missing or invalid, print "invalid" to stdout and exit 0. For valid input, print space-separated squares of indices 0 to `count-1` to stdout, followed by a newline, then exit 0. Errors during thread creation print "worker failed\n" to stderr and exit 1.

### Implementation
Map the C `atomic_size_t next` to `std::sync::atomic::AtomicUsize`. Use `fetch_add(1, Ordering::Relaxed)` for claiming indices. Store results in a shared `Vec<usize>` or array protected by atomic operations or mutexes to ensure thread-safe writes before printing. Launch exactly three worker threads using `std::thread::spawn` with `Arc<AtomicUsize>` and `Arc<Vec<Option<(usize, usize)>>>`. Join threads sequentially. Print output in index order after all joins complete.

### Boundary cases
Input outside 0–32 range must print "invalid". `count=0` should print an empty line (just newline). `count=32` fills the full buffer. Exceeding array bounds is prevented by the `if index < count` check returning `None`. Counter exhaustion handling ensures no overflow beyond logical limits, though `usize` arithmetic for squares must not panic on valid inputs within range.
