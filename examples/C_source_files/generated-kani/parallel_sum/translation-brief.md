## Rust interface
The standalone program exposes `pub fn chunk_sum(values: &[i32]) -> i64`. Main thread constructs two slices from the input array (split at `count / 2`) and calls `chunk_sum` on each via separate threads.

## Observable behavior
stdin receives an integer count ($0 \le count \le 64$) followed by that many integers. On success, stdout prints the total sum as a decimal integer string followed by `\n`. If input is malformed or missing, or if count is invalid, stdout prints "invalid". If thread creation fails after partial starts, stderr prints "worker failed" and exits with status 1.

## Implementation
Map C’s manual loop to Rust’s `values.iter().sum::<i64>()`, ensuring wide accumulation prevents `i32` overflow. The C code splits the array at `middle = count / 2`. Rust uses `split_at(middle)` or slicing `&values[..middle]` and `&values[middle..]`. Two workers are spawned using `std::thread::spawn`. Work ownership is transferred via closures capturing slice references (which do not move data, but require careful lifetime management; better to copy data into vectors if threads outlive the scope, or use scoped threads). Given the C model where threads access stack-allocated `values`, Rust must ensure thread safety. Since `chunk_sum` only reads, passing `&[i32]` requires the data to outlive the threads. Use `join_handles.join()` and ensure valid memory.

## Boundary cases
Empty input (`count=0`) yields sum 0. Truncated input causes "invalid". Count > 64 causes "invalid". Large values causing `i64` overflow are not caught by Rust's default wrapping behavior in release, but the contract implies correctness; however, `chunk_sum` uses `i64`, so standard overflow rules apply (wrap in debug, wrap or panic depending on settings). The C code allows count=0, resulting in empty chunks and valid output 0.
