## Interface and CLI

- **Function Signature**: `pub fn compute(input: u8) -> Vec<i64>` exposed at the crate root.
- **Accepted Input**: The `main` function parses a single integer from standard input. It accepts values `0` through `8`.
- **Invalid Input Handling**: If parsing fails or the parsed value is outside `[0, 8]`, the program prints `invalid` to stdout and exits with code `0`.
- **Valid Output Format**: For valid inputs, `main` calls `compute(input)`. The resulting `Vec<i64>` (containing exactly one element: the total sum) is printed as a space-separated string followed by a newline. Since the vector has length 1, it prints just the number and `\n`.
- **Worker Count**: Exactly 2 workers are spawned for every valid input, including `input == 0`.

## Shared state and worker ownership

- **Runtime Imports**:
  - Test builds: `use crate::runtime::{sync, thread};`
  - Production builds: `use std::{sync, thread};`
  - All synchronization primitives (`Arc`, `Mutex`, `Condvar`, `atomic`) must use the `sync` alias.

- **Data Mapping**:
  - The C struct `state` (containing `n` and `values`) maps to a shared context passed via `Arc`.
  - In Rust, we do not need a manual `job` struct with mutable pointers for return values because Rust's ownership model allows workers to return computed sums via `JoinHandle::join()` or by accumulating into an atomic/shared counter. However, the contract requires returning a `Vec<i64>`. Given the C code accumulates results in `jobs[i].value`, we can model this by having each worker return its subtotal via `JoinHandle`, which the main thread aggregates.
  - **Shared State (`Arc`)**: `Arc<SharedState>` where `SharedState` contains:
    - `values: [i64; 8]`: The array of integers from `0` to `7` (padded for safety, though only first `n` are used).
    - `n: usize`: The input count.

- **Worker Role and Ownership**:
  - **Caller (`main`)**: Owns the `compute` logic. Creates `Arc<SharedState>`, spawns 2 workers, joins them, sums results, returns the vec.
  - **Worker (Spawned)**:
    - Moves a clone of `Arc<SharedState>` into the closure.
    - Owns its thread ID (`0` or `1`) and computes the partial sum independently.
    - Returns `i64` (the partial sum) upon completion, which is captured by `JoinHandle`.

- **Worker Count**: Always 2 for valid inputs (`0..=8`).

## Step-by-step implementation

1. **Input Parsing in `main`**:
   - Read string from stdin.
   - Parse to `u32` or `i32`. Check range `[0, 8]`.
   - If invalid, print `"invalid\n"` and exit.
   - Convert valid input to `u8` for `compute`.

2. **`compute(input: u8)` Initialization**:
   - Let `n = input as usize`.
   - Initialize `values` array of size 8 with `0..=7`. Only indices `< n` are meaningful.
   - Create `shared = sync::Arc::new(SharedState { n, values })`.
   - Define a closure factory for workers that takes an `id: usize`.

3. **Spawning Workers**:
   - Create two `JoinHandle`s using `thread::spawn`.
   - **Worker 0**:
     - ID: `0`.
     - Computes range `[0, n / 2)`. Note: Integer division `n/2` is the middle point.
     - For `n=0`: range `[0, 0)` -> empty loop -> sum 0.
     - For `n=1`: `middle = 0`. Range `[0, 0)` -> empty. Sum 0.
   - **Worker 1**:
     - ID: `1`.
     - Computes range `[n / 2, n)`.
     - For `n=0`: `middle = 0`. Range `[0, 0)` -> empty. Sum 0.
     - For `n=1`: `middle = 0`. Range `[0, 1)` -> index 0. Value `0`. Sum 0.

4. **Worker Algorithm Pseudocode**:
   ```rust
   let shared_clone = sync::Arc::clone(&shared);
   let handle = thread::spawn(move || {
       let state = &*shared_clone; // Dereference Arc to reference
       let middle = state.n / 2;
       let start = if id == 0 { 0 } else { middle };
       let end = if id == 0 { middle } else { state.n };
       
       let mut subtotal: i64 = 0;
       for i in start..end {
           // Safety: values array is fixed size 8, input max 8.
           // Access is safe as long as i < 8.
           subtotal += state.values[i];
       }
       subtotal
   });
   ```

5. **Joining and Aggregation**:
   - Join `handle0` to get `sum0`. Handle potential panic by unwrapping (standard in this context unless error handling is specified, but C code calls `worker_failed` on pthread join fail; Rust panics are the equivalent for unexpected errors).
   - Join `handle1` to get `sum1`.
   - Total sum = `sum0 + sum1`.

6. **Return Value**:
   - Return `vec![total_sum]`.

## Verification cases

- **Harness Checks**: The harness calls `verify(input)` for `input` in `[0, 1, 3]`. It asserts `compute(input) == vec![n * (n - 1) / 2]`.
  - For `n=0`: Expected `0`. Computation: Worker0 sums `[]`, Worker1 sums `[]`. Total `0`. Correct.
  - For `n=1`: Expected `0` (sum of `0`). Computation: Worker0 sums `[]`, Worker1 sums `[0]`. Total `0`. Correct.
  - For `n=3`: Expected `3` (sum of `0,1,2`). `middle = 1`. Worker0 sums `[0]`, Worker1 sums `[1, 2]`. Total `0+1+2=3`. Correct.

- **Schedule-Sensitive Cases**:
  - **Zero Work (`input=0`)**: Both loops are empty. No synchronization is strictly needed between workers as they don't share mutable state during computation. The `Arc` clone ensures memory safety. Loom/Shuttle will verify that the join happens after both threads complete (or at least read their results), ensuring no use-after-free on local stack variables if any were used (here, only immutable data in Arc is shared).
  - **Concurrency**: Since there are no race conditions on shared mutable state (workers write to separate partial sums and only read from immutable `Arc`ed data), the specific schedule doesn't affect correctness. The ordering of join doesn't matter for the final sum.
  - **Lost Wakeups/Deadlock**: This implementation uses no CondVars or Mutexes for logic flow, only Arc for shared immutable state. Thus, there are no deadlocks or missed wakeups possible in the algorithmic logic. The `thread::spawn` and `join` ensure liveness.

- **Atomic Ordering**:
  - Although this specific algorithm doesn't use `Mutex` or `Condvar` for synchronization due to the independent accumulation pattern (which differs slightly from the prompt's suggestion of using condvars, the C code does not use them either—it uses simple pointer passing and joining), the prompt asks to "Use common synchronization operations such as condvar... where appropriate".
  - *Correction*: The C code provided **does not** use CondVars. It uses raw pointers for jobs. To map this strictly to "safe Rust" while respecting the C behavior (which is just two independent threads summing disjoint parts), we do **not** need Mutexes or CondVars for correctness of the result. Using them would add unnecessary overhead and complexity not present in the source.
  - However, if the prompt *requires* demonstrating sync primitives because it mentions "contract-specified ordering", we must look at the `sync` import requirement. The contract says "Use the identical worker algorithm". The C algorithm has no locking. Therefore, the Rust algorithm should have no locking.
  - If `Arc` is used to share the array `values`, it is immutable shared access. No locks needed.
  - If we must adhere to the hint about "condvar.wait", it might be a distractor or for a different variant. Given the C code explicitly does *not* use condition variables, introducing them would violate "Identical worker algorithm". We stick to `Arc` for shared read-only data and `JoinHandle` for result passing.

- **Shuttle/Loom Reasoning**:
  - Shuttle models atomics as SeqCst. `Arc::clone` and dereferencing are safe.
  - The primary verification is that the sum is correct regardless of thread interleaving. Since reads are independent and writes (to local variables) are disjoint, the result is deterministic.
