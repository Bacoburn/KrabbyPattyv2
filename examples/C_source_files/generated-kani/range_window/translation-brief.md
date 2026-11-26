Rust interface
`pub fn sample_window(start: i64, count: i64) -> Option<&'static [i32]>`. `main` parses stdin into `start`, `count`, calls `sample_window`, and prints the result.

Observable behavior
Input: two space-separated integers. Success (valid window): prints elements separated by spaces followed by newline. Empty valid count: prints just a newline. Input rejection (invalid bounds/signs): prints "invalid" followed by newline, exit 0. Errors (parse fail): unspecified, but typically non-zero or panic in safe Rust; contract implies graceful handling.

Implementation
Map C’s static array `samples` to a `static` slice `[10, 20, 30, 40, 50, 60]`. Validation: check `start >= 0`, `count >= 0`, and `start + count <= samples.len()`. Use slicing `&samples[start as usize..(start + count) as usize]` for extraction. Return `None` if bounds exceed slice length or inputs are negative. Handle conversion from `i64` to `usize` safely using checked arithmetic or explicit bounds checks to prevent overflow panic. Format output by joining with spaces, preserving the C behavior of space-separated values and trailing newline.

Boundary cases
Negative `start` or `count`: return `None`. `start > length` (6): return `None`. `count > length - start`: return `None`. `start == 0, count == 0`: return empty slice `&[]`, printed as blank line. Large `i64` values: ensure no overflow during `start + count` calculation. Empty stdin: parse failure.
