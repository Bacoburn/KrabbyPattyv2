Rust interface
Function: `pub fn next_item(sent: usize, count: usize) -> Option<usize>`
Callers: The producer calls this to retrieve the next item in the sequence. It passes `sent` (number of already sent items) and `count` (total limit).

Observable behavior
Input: stdin provides an integer `count`. Valid range is 0–100 via `%4d`.
Success (0 ≤ count ≤ 100): stdout prints numbers 1 through `count`, separated by single spaces, followed by a newline. Exit status 0.
Invalid input (EOF, non-integer, or >100): stdout prints "invalid". Exit status 0.
Internal errors: If thread creation fails, stderr prints "worker failed", exit status 1.

Implementation
Map `queue` struct to `std::sync::Condvar`, `Mutex<BoundedQueue>`. The producer is a single worker thread generating items via `next_item`. Since the contract isolates sequence logic from scheduling, the Rust implementation can use `std::sync::mpsc::channel` with capacity 4 to replace the C queue. The main thread consumes from the receiver. No manual synchronization is needed for the item sequence itself; `next_item` provides the deterministic order. Join the producer thread before printing success status.

Boundary cases
1. Count > 100: Rejects input, prints "invalid", exits 0.
2. Empty input / EOF: Rejects input, prints "invalid", exits 0.
3. Truncated integer (e.g., partial read): `scanf` fails, rejects input.
4. count = 0: Producer sends nothing; consumer loop runs zero times. Prints empty line `\n`. Exit 0.
5. count = 100: Maximum valid case. Prints 1..100 space-separated.
6. Overflow in C logic: The C code uses `int` for values and `size_t` for indices. Rust `usize` handles indexing safely; `count` is bounded to prevent logical overflow issues inherent in the modulo arithmetic of the fixed-size buffer.
