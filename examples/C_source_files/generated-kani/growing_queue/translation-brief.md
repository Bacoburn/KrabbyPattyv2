Rust interface
`pub fn enqueue(queue: &mut Vec<i32>, value: i32) -> bool` is called sequentially for each parsed integer. It must enforce a hard capacity of 32 elements, returning `true` on successful append and `false` if full, leaving the queue unmodified.

Observable behavior
stdin provides an integer $N$ (0–32) followed by $N$ integers. If the first token is outside 0–32 or missing, print "invalid" to stdout and exit 0. If a subsequent parse fails, print "invalid" to stdout and exit 0. On success, print space-separated values to stdout followed by a newline, then exit 0. If memory allocation fails (simulated via Rust's panic in tests, but spec implies handling), the C code exits 1 with "allocation failed" on stderr. The Rust interface itself does not handle I/O; the host CLI does.

Implementation
Use `Vec<i32>` for the dynamic array. In `enqueue`, check `queue.len() < 32`. If true, call `push(value)` and return `true`. If false, return `false`. This replaces C's manual `realloc` loop and pointer management with safe Rust collection operations. No concurrency is required; execution is single-threaded and sequential.

Boundary cases
1. Empty input or non-integer first token: Exits 0, prints "invalid".
2. Requested count > 32: Invalid per C logic (`requested > 32` check).
3. Queue full (len == 32): `enqueue` returns `false`; host must stop adding items.
4. Capacity limits: Strictly capped at 32 elements, matching the symbolic proof bounds.
