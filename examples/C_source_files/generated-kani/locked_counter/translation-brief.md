Rust interface
The contract exposes `pub fn increment_one(total: &mut u32)`. The main function initializes a shared counter and spawns two worker threads. Each worker calls `increment_one` inside a loop determined by CLI input, ensuring the guard is held per iteration as specified.

Observable behavior
stdin provides an integer via scanf formatted `%5d`. Input must be 0–1000; invalid input yields stdout "invalid" and exit status 0. Success triggers two workers to increment a shared counter. Upon completion, stdout prints the final total (repetitions * 2) followed by a newline. If thread creation fails, stderr receives "worker failed\n" and exit status is 1.

Implementation
Map `pthread_mutex` to `std::sync::Mutex<u32>`. Workers use `Arc<Mutex<u32>>` for shared ownership. Each iteration locks the mutex, calls `increment_one`, then drops the guard. Use `std::thread::Builder::spawn` for creation and `JoinHandle::join` for synchronization. Output order is deterministic due to joining before printing. Manual memory management obligations are replaced by Rust’s ownership model and RAII guards.

Boundary cases
Zero repetitions result in total 0. Input of exactly 1000 results in total 2000, covering the proof range. Inputs > 1000 or non-integers trigger "invalid". Truncated reads fail scanf equivalence, triggering rejection. Overflow is impossible as u32 max far exceeds 2000. Thread spawn failure returns error status 1 immediately after partial cleanup.
