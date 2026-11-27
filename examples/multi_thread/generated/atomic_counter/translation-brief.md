## Rust interface

**Public Function**: `pub fn compute(input: u8) -> Vec<i64>`

**Call Sites**: The CLI harness validates input (0–8) and invokes `compute`. Workers do not call `compute` directly; they execute closure logic passed to the concurrency primitives.

## Observable behavior

**Input**: Reads an integer from stdin via `scanf("%2d")`. Accepts 0 through 8.
**Success Output**: Prints the final atomic counter value (always `input * 2`) followed by a newline to stdout. Exit status 0.
**Input Rejection**: If input is non-numeric or outside 0–8, prints "invalid" to stdout and exits with status 0.
**Errors**: If thread creation or joining fails (impossible in standard Rust without unsafe), stderr prints "worker failed" and exits with failure status.

## Implementation

Map the C `atomic_int` to `std::sync::atomic::AtomicI64`. Use two workers per invocation. Create two `JoinHandle`s using a closure that performs `input` iterations of `fetch_add(1, Ordering::Relaxed)` on the shared atomic counter. The counter must be wrapped in `Arc` for shared ownership across threads. Join both handles sequentially or in parallel before extracting the final value via `load(Ordering::Relaxed)`. Return the result as a single-element `Vec<i64>` containing the count.

## Boundary cases

*   **Empty/Invalid Input**: CLI must reject non-numbers or values >8, printing "invalid".
*   **Zero Input**: Workers spawn but loop 0 times; function returns `Vec<i64>([0])`.
*   **Truncated Reads**: If `scanf` fails mid-input, treat as invalid.
*   **Overflow**: `input * 2` for max input (8) is 16, well within `i64` limits. No overflow risk.
