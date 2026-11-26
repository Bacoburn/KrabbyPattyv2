Rust interface
The standalone program must call `frame_stats(input: &[u8]) -> Option<(usize, u32)>`. It reads all bytes from stdin into a buffer and passes it to this helper. The function is not async or multi-threaded.

Observable behavior
Input is read byte-by-byte from stdin. First byte is treated as an unsigned length `n`. If EOF occurs immediately, or if `n` exceeds 8, or if fewer than `n` payload bytes follow (truncation), the program outputs "invalid" to stdout and exits with status 0. On success, it outputs exactly "%d %u\n" where `%d` is `n` and `%u` is the sum of the `n` payload bytes modulo 2^32. Trailing input bytes are ignored. No stderr output is specified for normal cases; errors are handled via exit code 0 and "invalid".

Implementation
Map the C logic: read first byte as length. Check if length <= 8 and sufficient payload exists. Use Rust’s `std::io::Read` to fill a `[u8; 8]`. Compute sum using `iter().sum::<u32>()`. Since no concurrency is needed, worker count is 1. No synchronization or joining required. Output order is determined by the single thread.

Boundary cases
Most likely errors: 1) Length > 8 (oversized): returns None → prints "invalid". 2) EOF after length byte (truncation): returns None → "invalid". 3) Empty input (EOF immediately): returns None → "invalid". 4) Zero-length frame: valid if at least one byte consumed; sum is 0. 5) Payload bytes summing to >= 2^32: overflow in C `unsigned int` wraps around; Rust `u32::sum()` also wraps, so behavior matches.
