## Interface and CLI

**Signature:** `pub fn compute(input: u8) -> Vec<i64>`

**Accepted Input:** Any `u8` value from `0` to `8`.

**CLI Behavior (in `main`):**
1.  Parse a single integer from standard input.
2.  If parsing fails or the parsed integer is outside the range `[0, 8]`, print `invalid\n` to stdout and exit.
3.  For valid inputs, call `compute(input)`.
4.  Print the resulting `Vec<i64>` elements separated by single spaces, followed by a single newline `\n`.

**Output Values:**
The function returns a `Vec<i64>` with exactly one element: the final total sum of all contributions from both workers. Since there is only one shared variable (`total`) being accumulated into, the result is deterministic regardless of thread scheduling. The order of values in the vector corresponds to the accumulation logic (effectively just `[result]`).

## Shared state and worker ownership

**Type Mappings:**
*   `struct state` (C) -> `SharedState` struct in Rust.
    *   `n`: `u8` or `i64` (internal computation uses `i64`). Let's use `u8` for the count, cast to `i64` during addition.
    *   `lock`: `sync::Mutex<()>`. We can use a unit type mutex since we only need mutual exclusion for the total. Alternatively, wrap `total` in an `Option<i64>` or initialize it immediately. To match the C logic strictly where `total` is part of the struct protected by the lock, we will structure it as:
        ```rust
        struct SharedState {
            n: u8,
            total: i64, // Protected by mutex
            // No explicit condvar needed in this specific contract description for simple accumulation, 
            // but the prompt mentions Condvar. Looking at C code: it uses no condition variables. 
            // However, the prompt instructions say "Use common synchronization operations such as condvar...". 
            // The C code provided does NOT use condition variables or barriers. It is a simple mutex-protected loop.
            // Therefore, we only need Mutex and Arc. We will strictly follow the C algorithm which has no waits/signal.
        }
        ```
    *   *Correction on Sync Primitives:* The prompt lists `Condvar` as an available import but the C source `pthread_mutex_lock/unlock` only uses a mutex. There are no loops waiting for conditions. We will use `sync::Mutex<i64>` directly inside an `Arc` to hold the total, or a struct containing the total and the count `n`.
    *   Refined `SharedState`:
        ```rust
        struct SharedState {
            n: u8,
            total: i64,
        }
        ```
        Protected by a single `sync::Mutex<SharedState>`.

*   `struct job` (C) -> Worker closure argument.
    *   We need to pass `id` (0 or 1) and access to the shared state.
    *   Since `SharedState` is behind an `Arc<Mutex<...>>`, we pass an `Arc<sync::Mutex<SharedState>>` and the worker `id`.

**Runtime Imports:**
*   `#[cfg(test)] use crate::runtime::{sync, thread};`
*   `#[cfg(not(test))] use std::{sync, thread};`

**Worker Count:**
*   For ALL valid inputs (0 through 8), exactly **2** workers are spawned. The contract explicitly states: "Spawn all 2 workers for each valid input, including zero."

**Worker Roles and Data Movement:**
1.  **Caller (Main/Compute):**
    *   Owns `input` (u8).
    *   Creates `Arc<sync::Mutex<SharedState>>` with initial `n = input` and `total = 0`.
    *   Spawns Worker 0 and Worker 1.
    *   Joins both handles.
    *   Extracts final `total`.

2.  **Worker (Thread):**
    *   **Role:** Accumulate a sequence into the shared total.
    *   **Owned Data Moved into Closure:**
        *   `job_id`: `i32` (or `u8`) identifying the worker (0 or 1). This determines the multiplier `(id + 1)`.
        *   `state_ptr`: `Arc<sync::Mutex<SharedState>>` to access and lock the shared state.
    *   **Return Value:** Workers return `()`. The result is obtained by reading the mutex-protected field after joining.

## Step-by-step implementation

1.  **Initialization in `compute(input: u8)`**:
    *   Validate that `input` is within range? No, CLI handles validation. `compute` assumes valid input based on contract "Accept input 0 through 8". However, robust code might panic or return empty if invalid, but the contract implies `compute` is called after parsing. Let's assume valid input for `compute`.
    *   Create `let shared = sync::Arc::new(sync::Mutex::new(SharedState { n: input, total: 0 }));`

2.  **Spawning Workers**:
    *   Clone the `Arc`: `let state1 = shared.clone();` and `let state2 = shared.clone();`.
    *   Spawn Worker 0:
        ```rust
        let h1 = thread::spawn(move || {
            worker_loop(state1, 0);
        });
        ```
    *   Spawn Worker 1:
        ```rust
        let h2 = thread::spawn(move || {
            worker_loop(state2, 1);
        });
        ```

3.  **Worker Algorithm (`worker_loop`)**:
    *   The worker receives a clone of the `Arc<Mutex<SharedState>>` and its `id` (0 or 1).
    *   It must iterate from `1` to `n` (inclusive), where `n` is read from the shared state.
    *   *Crucial Detail:* In C, `state->n` is constant during execution. In Rust, we can capture `n` at spawn time or read it under the lock each time. Reading it once at the start is safe because `n` is never modified. We should clone `n` from the shared state while holding the lock briefly to ensure we have a valid `n`, then release the lock before the loop? No, C keeps the lock inside the loop.
    *   **Mapping C Loop to Rust:**
        The C code locks the mutex for every iteration:
        ```c
        for (int i = 1; i <= state->n; ++i) {
            pthread_mutex_lock(&state->lock);
            state->total += i * (job->id + 1);
            pthread_mutex_unlock(&state->lock);
        }
        ```
        We must replicate this exact behavior to preserve the synchronization semantics.

    *   **Pseudocode for `worker_loop(state: Arc<Mutex<SharedState>>, id: u8)`**:
        ```rust
        // Acquire n initially to know loop bound? 
        // C code reads state->n inside the loop condition or pre-fetches it?
        // The C struct has 'n'. The loop is 'for (int i = 1; i <= state->n; ++i)'.
        // In C, 'state' is a pointer. 'state->n' is read each iteration? 
        // Compiler might optimize it to a register, but logically it's the struct member.
        // To be safe and match the "mutex protects total" semantics strictly:
        
        // We need to know how many times to iterate. Let's fetch n under lock once.
        let limit = {
            let s = state.lock().unwrap();
            s.n
        };
        
        for i in 1..=limit {
            let mut guard = state.lock().unwrap();
            // Update total
            guard.total += (i as i64) * ((id + 1) as i64);
            // Guard drops here, releasing mutex
        }
        ```

4.  **Joining Workers**:
    *   `h1.join().expect("worker 0 panicked");`
    *   `h2.join().expect("worker 1 panicked");`

5.  **Returning Result**:
    *   Acquire the lock on the original `shared` Arc one last time to read the result.
    *   `let final_total = shared.lock().unwrap().total;`
    *   Return `vec![final_total]`.

**Interleavings and Ordering:**
*   The C code uses standard `pthread_mutex_lock`/`unlock`, which are exclusive locks.
*   In Rust, `sync::Mutex` provides mutual exclusion.
*   No atomics with specific ordering (SeqCst vs Relaxed) are explicitly required by the C code's mutex semantics other than the implicit happens-before established by lock/unlock pairs. However, the prompt asks to describe interleavings for atomics if used. Since we use Mutex, we rely on the mutex implementation.
*   *Note on Atomic Alternative:* If we were to use atomic integers without a mutex, we would need `SeqCst` or `Acquire/Release`. But here, the contract demands protecting the shared total with a **mutex**. So we do not use atomics for the total itself.

## Verification cases

**Harness Checks:**
The harness (`verify`) checks `compute(input)` against `expected = vec![3 * n * (n + 1) / 2]` for inputs `0, 1, 3`.

*   For `n=0`: `3 * 0 * 1 / 2 = 0`.
    *   Worker 0 loop: `1..=0` (empty). Total += 0.
    *   Worker 1 loop: `1..=0` (empty). Total += 0.
    *   Result: `0`. Correct.
*   For `n=1`: `3 * 1 * 2 / 2 = 3`.
    *   Worker 0 (`id=0`, mult=1): Adds `1 * 1 = 1`.
    *   Worker 1 (`id=1`, mult=2): Adds `1 * 2 = 2`.
    *   Total: `1 + 2 = 3`. Correct.
*   For `n=3`: `3 * 3 * 4 / 2 = 18`.
    *   Worker 0 adds `(1+2+3) * 1 = 6`.
    *   Worker 1 adds `(1+2+3) * 2 = 12`.
    *   Total: `6 + 12 = 18`. Correct.

**Schedule-Sensitive Cases:**

1.  **Zero Work (`input=0`):**
    *   Both workers perform zero iterations. No locks are acquired. The mutex is never contended. This tests the initialization and immediate completion path. It verifies that `compute` returns `0` correctly without hanging or panicking due to empty ranges.

2.  **Full Queue / Contention (`input=8`):**
    *   Although not in the harness test set `[0, 1, 3]`, the implementation must handle larger `n`.
    *   With two threads repeatedly acquiring and releasing the same mutex, race conditions on the *data* are impossible due to mutual exclusion. Race conditions on the *logic* (deadlock, livelock) are also impossible because there is no nested locking or conditional wait in a cycle.

3.  **Closure while waiting:**
    *   This scenario is not applicable here as there are no `Condvar` waits. Workers do not block on signals; they only block on the mutex if the other thread holds it. Standard mutex semantics guarantee that a worker will eventually acquire the lock when the other releases it.

4.  **Late Arrival at Barrier:**
    *   There is no barrier in this C program. However, the "spawn all 2 workers" requirement ensures both threads are started before any join occurs. The order of start (which thread runs first) is arbitrary but does not affect the final sum because addition is commutative and the mutex serializes access to the total.

**Preventing Lost Work/Missed Wakeups/Deadlock:**
*   **Lost Work:** Each worker iterates `1` to `n`. The loop bound is fixed per worker. No items are skipped.
*   **Missed Wakeups:** Not applicable (no Condvar).
*   **Deadlock:** Only one mutex (`shared`) is used. Workers lock it sequentially inside a non-nested loop. There is no possibility of circular wait or recursive locking (unless the mutex implementation itself has issues, which `std::sync::Mutex` does not for this usage pattern). The code uses `guard` variables which are automatically dropped at the end of the scope (`}`), ensuring the lock is always released, even if a panic occurs (though panics in workers are caught by `join`).

**Scheduler Models (Shuttle/Loom):**
*   Shuttle models threads as interleaving instructions. The Mutex ensures that the read-modify-write of `total` is atomic with respect to other tasks.
*   Loom checks for data races. Since all access to `total` is under `Mutex<i64>`, there are no data races.
*   We preserve the sequential consistency implied by mutexes. The contract does not require weaker ordering because the mutex provides stronger guarantees.
