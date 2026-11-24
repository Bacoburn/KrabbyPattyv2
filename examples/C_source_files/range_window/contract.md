Expose this function at the root of the standalone Rust program.

```rust
pub fn sample_window(start: i64, count: i64) -> Option<&'static [i32]>
```

Return a slice of `[10, 20, 30, 40, 50, 60]` for a valid start and count,
including an empty slice for a valid zero count. Return `None` for invalid
ranges, including negative arguments and any range that exceeds the samples.
The function must be deterministic, handle every pair of `i64` values without
panicking, and perform no I/O. Have `main` call `sample_window` for parsed
inputs and format the result as required by the C program. Keep the function
the same in ordinary Rust builds and under Kani. Leave the proof harness to
the verifier.
