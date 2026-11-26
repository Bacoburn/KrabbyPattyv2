Rust interface
`pub fn score_order(left: i32, left_order: usize, right: i32, right_order: usize) -> std::cmp::Ordering`. The standalone program reads input, collects `(score, index)` tuples, and uses `std::slice::sort_by` or `sort_by_key` with this helper to order records.

Observable behavior
Input is a count (0–32) followed by N name/score pairs from stdin. Valid output prints each "name score" on a new line, sorted by descending score then ascending original index. Exit status 0 for success or invalid input. Stdout contains the sorted list. Stderr is unused. "invalid" is printed to stdout if the count is not a single integer in [0, 32] or if pair parsing fails (e.g., malformed name/score), and the program exits with status 0 immediately.

Implementation
Map `scanf` parsing to `std::io::BufRead`. Use `u16` or `i32` for scores; use `usize` for indices. The contract mandates avoiding subtraction overflow in comparisons, so implement `score_order` using `left.cmp(&right)` for scores and `left_order.cmp(&right_order)` for indices explicitly, rather than arithmetic. Use `Vec<(String, i32, usize)>` to store records. Sort in-place.

Boundary cases
Count is 0: Print nothing, exit 0. Count > 32 or < 0: Print "invalid", exit 0. Truncated input (e.g., missing name): Print "invalid", exit 0. Score boundaries (`i32::MIN`, `i32::MAX`): Handled safely by comparison logic without subtraction. Duplicate scores: Preserved stability via original index ordering as specified.
