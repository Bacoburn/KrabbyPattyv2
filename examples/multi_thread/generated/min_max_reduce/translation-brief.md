## Interface and CLI

**Signature:** `pub fn compute(input: u8) -> Vec<i64>` at crate root.

**Input Handling (in `main`):**
- Read integer from stdin using standard I/O primitives (e.g., `std::io::stdin`).
- Validate range: `0 <= input <= 8`.
- If invalid, print `"invalid\n"` to stdout and exit (or return appropriate error/termination logic, though contract implies program flow).
- If valid, call `compute(input)`.

**Output Handling (in `main`):**
- The function `compute` returns a `Vec<i64>`.
- If the vector is empty (input 0), print a blank line `\n`.
- If the vector contains two elements `[min, max]`, print them separated by a space followed by a newline: `"{min} {max}\n"`.
- **Order Guarantees:** The output order is strictly defined by the algorithm's final merge step, not thread completion order. The first element is always the global minimum, the second is always the global maximum. Thread interleaving affects *which* worker computes which part of the min/max, but not the final returned values because `merge_extrema` combines results deterministically.

## Shared state and worker ownership

**Data Mapping:**
- C `struct state` (containing `n`) and `struct job` (containing `min`, `max`) are replaced by owned data passed into closures via `move`. No shared mutable heap state (`Arc<Mutex>` or `Arc<Condvar>`) is required because the C program uses independent per-thread accumulators. The Rust contract explicitly defines a partitioned reduction where each worker computes its own shard and returns the result.
- **Worker Count:** Always exactly **2** for valid inputs (0–8).
    - Input 0: Two workers spawn, receive empty shards (`None`).
    - Input 1: Two workers spawn; Worker 0 gets index 0, Worker 1 gets no indices (empty shard).
    - Inputs > 1: Workers get partitioned indices.

**Imports:**
```rust
#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};
```

**Worker Roles and Ownership:**
- **`reduce_shard(n: u8, id: u8)`**: The algorithmic helper. It calculates the sequence `5 - 2*i` for `i` starting at `id`, stepping by 2, while `i < n`. It computes local min/max.
    - If no indices are processed (e.g., `n=0` or `n=1` and `id=1`), it returns `None`.
    - Otherwise, it returns `Some((local_min, local_max))`.
- **Closure Capture**: Each `thread::spawn` captures `input` (u8) and `id` (u8) by value. No shared references are passed.
- **Handles**: The caller (`compute`) stores `JoinHandle`s in a `Vec` and joins them sequentially after spawning both.

## Step-by-step implementation

1.  **Initialization**:
    - Validate input in `main`. Pass valid `input: u8` to `compute`.
    - Inside `compute`, initialize an empty vector `workers: Vec<thread::JoinHandle<Option<(i64, i64)>>>`.

2.  **Spawning Workers**:
    - Iterate `id` from `0` to `1`.
    - For each `id`, clone `input` (implicit in move closure for small types) and push the spawn result to `workers`:
      ```rust
      workers.push(thread::spawn(move || reduce_shard(input, id)));
      ```
    - This ensures both workers are started before any joining occurs.

3.  **Worker Algorithm (`reduce_shard`)**:
    - Initialize `local_min = i64::MAX`, `local_max = i64::MIN`.
    - Loop `i` from `id` to `input` (exclusive) with step `2`:
        - Compute `value = 5_i64 - 2 * i64::from(i)`.
        - Update `local_min = min(local_min, value)`.
        - Update `local_max = max(local_max, value)`.
    - If no iterations occurred (shard empty), return `None`.
    - Else, return `Some((local_min, local_max))`.

4.  **Joining and Merging**:
    - Initialize `extrema: Option<(i64, i64)> = None`.
    - Iterate through `workers`:
        - Call `worker.join().unwrap()` to get `Option<(i64, i64)>`.
        - Update `extrema` using `merge_extrema(extrema, result)`:
            ```rust
            fn merge_extrema(current: Option<(i64, i64)>, other: Option<(i64, i64)>) -> Option<(i64, i64)> {
                match (current, other) {
                    (Some((min1, max1)), Some((min2, max2))) => {
                        Some((*min1.min(min2), *max1.max(max2)))
                    }
                    (Some(pair), None) | (None, Some(pair)) => Some(pair),
                    (None, None) => None,
                }
            }
            ```
    - Note: `std::cmp::{min, max}` or manual comparison can be used.

5.  **Returning Result**:
    - If `extrema` is `None` (both shards empty), return `vec![]`.
    - If `extrema` is `Some((min, max))`, return `vec![min, max]`.

## Verification cases

**Harness Checks:**
- The harness verifies inputs `0`, `1`, and `3`.
- **Input 0**: Expected `[]`. Both workers get empty shards. `reduce_shard` returns `None` for both. Merge yields `None`. Result `vec![]`.
- **Input 1**: Expected `[5, 5]`. Worker 0 processes index 0: `5 - 2*0 = 5`. Min=5, Max=5. Worker 1 gets no indices (start 1, step 2, bound 1 -> loop doesn't run). Returns `None`. Merge of `Some((5,5))` and `None` is `Some((5,5))`. Result `vec![5, 5]`.
- **Input 3**: Expected `[1, 5]`.
    - Worker 0 (id=0): Indices 0, 2.
        - i=0: val=5. min=5, max=5.
        - i=2: val=5-4=1. min=1, max=5.
    - Worker 1 (id=1): Indices 1.
        - i=1: val=5-2=3. min=3, max=3.
    - Merge: min(1,3)=1, max(5,3)=5. Result `vec![1, 5]`.

**Schedule-Sensitive Cases & Safety:**
- **Zero Work/Empty Shards**: Handled by returning `None`. The merge logic correctly propagates existing data or results in empty output if all are `None`. No risk of reading uninitialized min/max values because `Option` distinguishes "empty result" from "computed result".
- **No Shared State Deadlocks**: Since no `Mutex`, `Condvar`, or shared `Arc` is used between workers, there is no possibility of deadlock or contention. The only synchronization is at the `join` points.
- **Atomic Operations**: None required. The data race freedom comes from partitioning input indices exclusively to each worker (index `i` is processed by exactly one worker determined by `i % 2 == id`) and returning owned results.
- **Ordering**: With no shared mutable state, memory ordering models (`SeqCst`, etc.) are irrelevant for correctness of data flow between workers, though the test runtime may enforce `SeqCst` semantics on the underlying join/stack operations. The algorithm is safe under Loom/Shuttle because it eliminates shared mutation entirely within the critical parallel section.
- **Late Arrival**: Not applicable as there are no barriers; workers run independently until join.
