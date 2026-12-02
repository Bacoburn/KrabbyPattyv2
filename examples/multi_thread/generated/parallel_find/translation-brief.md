## Interface and CLI

The crate root must expose `pub fn compute(input: u8) -> Vec<i64>`.
The `main` function is responsible for I/O:
1.  **Input Parsing**: Read a single integer from standard input.
2.  **Validation**: If parsing fails or the value is outside the range `[0, 8]`, print `invalid` to stdout and exit with code 0.
3.  **Computation**: Call `compute(input)`.
4.  **Output**: Print the resulting vector's elements separated by single spaces, followed by a single newline character.

**Output Specification**:
-   For valid input `n`: The output is the smallest index `i` in `[0, n)` such that `i % 3 == 1`. If multiple indices satisfy this, only the minimum is returned (wrapped in a `Vec<i64>` of length 1). If no such index exists (e.g., input `0` or `1`), the result is `[-1]`.
-   For invalid input: Output exactly `invalid\n`.

**Worker Count**:
-   Exactly **2** workers are spawned for every valid input, including `0`. This is hardcoded in the contract (`WORKERS = 2`) and confirmed by the harness check.

## Shared state and worker ownership

**Data Mapping**:
-   **`struct state` (C)** $\rightarrow$ `Arc<Mutex<State>>` (Rust).
    -   `n: int` $\rightarrow$ `n: u8`. Stored inside the mutex guard or initial state. Since `n` is immutable after creation, it can be stored in `Mutex<State>` alongside `best`.
    -   `lock: pthread_mutex_t` $\rightarrow$ Handled by `sync::Mutex`.
    -   `best: int` $\rightarrow$ `best: i64`. Initialized to `-1`.
-   **`struct job` (C)** $\rightarrow$ `Job` struct passed into the closure.
    -   `state: struct state *` $\rightarrow$ `Arc<Mutex<State>>`. Cloned for each worker.
    -   `id: int` $\rightarrow$ `id: usize`. Unique identifier for the worker ($0$ or $1$).

**Runtime Imports**:
-   `sync::Arc`, `sync::Mutex`, `sync::Condvar` (if needed, though not strictly used in C, the plan allows it; however, the C code uses no Condvar. The prompt asks to "Use common synchronization operations... where appropriate". The C code relies solely on mutex locking during iteration. No condition variable is required for the algorithm itself, but we must structure the state correctly.)
-   `thread::spawn`, `thread::JoinHandle`.

**Initial Values**:
-   `State { best: -1i64 }` inside the Mutex.
-   `n` is stored separately or inside the mutex. To avoid passing `n` into every worker via Arc, we can store it in the struct or pass it as a separate immutable value. The C code passes `state->n`. We will wrap `n` and `best` in a struct protected by the Mutex to match the "shared through sync::Arc" requirement precisely, although `n` could be captured from outside. Given the contract says "data shared through sync::Arc", we will encapsulate the mutable state (`best`) and potentially `n` if it needs to change (it doesn't here). To strictly follow the mapping of `struct state`, we'll use `Arc<Mutex<State>>`.

**Worker Ownership**:
-   **Worker 0**: Searches indices $0, 2, 4, \dots$ below `input`. Checks if index $\% 3 == 1$. Updates `best` if new match is smaller.
-   **Worker 1**: Searches indices $1, 3, 5, \dots$ below `input`. Checks if index $\% 3 == 1$. Updates `best` if new match is smaller.
-   **Closure Content**: Each worker owns a clone of the `Arc<Mutex<State>>` and its own `id` (`usize`).
-   **Handles**: The caller (main thread) retains the vector of `JoinHandle`s and joins them sequentially or in parallel.

## Step-by-step implementation

1.  **Initialization**:
    -   Create `State { best: -1i64 }`.
    -   Wrap in `Arc<Mutex<State>>`: `let state = Arc::new(Mutex::new(State { best: -1 }));`
    -   Store input `n` (`u8`) as a local variable.

2.  **Spawning Workers**:
    -   Initialize a vector `handles: Vec<JoinHandle<()>>`.
    -   Loop `id` from $0$ to $1$:
        -   Clone the `Arc`: `let state_clone = Arc::clone(&state);`
        -   Spawn thread: `thread::spawn(move || { ... })`.
        -   Inside the closure:
            1.  Acquire the lock: `let mut guard = match state_clone.lock() { Ok(g) => g, Err(poisoned) => poisoned.into_inner() };`
            2.  Iterate `i` starting at `id`, incrementing by `WORKERS` ($2$), while `i < n`:
                -   Check predicate: `if i % 3 == 1`.
                -   If true, update `best`:
                    -   `if guard.best == -1 || (i as i64) < guard.best { guard.best = i as i64; }`
                -   *Note*: The C code locks inside the loop. This is inefficient but required for correctness in this specific interleaving model where any thread can update `best`. In Rust, we keep the lock held during the critical section for each candidate.
            3.  Drop the guard (implicit at end of scope or explicit).

    *Correction on Algorithm Derivation*: The C code acquires the lock *inside* the loop for every potential match. It does not hold the lock across iterations. This is crucial for concurrency but also introduces race conditions if not handled carefully (though `best` updates are monotonic in a specific way here: it only decreases or stays same? No, it sets to the smallest found so far).
    Wait, `state->best < 0 || i < state->best`. Since we want the *smallest* match, and indices increase, if we find a valid index, it might be larger than the current best (if another worker found one earlier). We only update if `i` is smaller.
    Actually, since both workers scan disjoint sets of indices (evens vs odds), they will eventually cover all numbers. Worker 1 starts at 1. If $n > 1$, Worker 1 finds index 1 immediately (since $1 \% 3 == 1$). Index 1 is the smallest possible positive integer satisfying the condition.
    Therefore, if $n > 1$, the answer is always `1`.
    If $n \le 1$, no index satisfies $i < n$ and $i \% 3 == 1$. Result `-1`.

    Let's refine the loop to match C behavior exactly for verification purposes, even if optimized.
    
    Pseudocode inside worker closure:
    ```rust
    let mut current = id as i64; // Use i64 to match best type
    let n_i64 = n as i64;
    while current < n_i64 {
        if current % 3 == 1 {
            let mut guard = state_clone.lock().unwrap();
            if guard.best == -1 || current < guard.best {
                guard.best = current;
            }
            // Drop guard here to allow other threads to update best
        }
        current += WORKERS as i64;
    }
    ```

3.  **Joining**:
    -   After spawning, iterate through `handles`.
    -   For each handle, call `join().unwrap()`.
    -   This ensures all workers have completed their scans before reading the final result.

4.  **Result Retrieval**:
    -   Lock the state mutex: `let guard = state.lock().unwrap();`
    -   Read `best`.
    -   Drop guard.
    -   Return `vec![best]`.

5.  **Ordering and Interleavings**:
    -   The `Mutex` serializes access to `best`.
    -   `Arc` reference counting is atomic (default ordering).
    -   No explicit atomics with weaker orderings are needed because the Mutex provides full barrier semantics.
    -   Safety: The "observer" (main thread) runs *after* all joins, so it sees the final state of `best`. Any worker reading `best` while holding the lock sees a consistent value.

## Verification cases

The harness checks inputs `0`, `2`, and `6`.

1.  **Input 0**:
    -   Loop condition $i < 0$ fails immediately for both workers.
    -   `best` remains `-1`.
    -   Expected: `[-1]`.
    -   Schedule sensitivity: None. No locks acquired.

2.  **Input 2**:
    -   Worker 0 (id=0): Indices $0, 2, \dots$. $0 < 2$. $0 \% 3 = 0 \neq 1$. Next is 2 (not $< 2$). Loop ends.
    -   Worker 1 (id=1): Indices $1, 3, \dots$. $1 < 2$. $1 \% 3 = 1$. Matches.
        -   Locks mutex. `best` is `-1`. Updates `best` to `1`. Unlocks.
        -   Next index 3 (not $< 2$). Loop ends.
    -   Result: `1`.
    -   Schedule sensitivity: If Worker 0 ran first and found a match (it won't here, but theoretically), it would update. Here only Worker 1 finds a match. The result is deterministically `1` regardless of schedule because index 1 is the unique candidate $< 2$ satisfying the modulo condition.

3.  **Input 6**:
    -   Candidates $< 6$ with $i \% 3 == 1$: $1, 4$.
    -   Worker 0 (id=0): Indices $0, 2, 4$.
        -   $i=0$: No match.
        -   $i=2$: No match.
        -   $i=4$: Match ($4 \% 3 = 1$). Updates `best` to `4` (if currently `-1`) or compares with existing `best`.
    -   Worker 1 (id=1): Indices $1, 3, 5$.
        -   $i=1$: Match. Updates `best` to `1`.
        -   $i=3$: No match ($3 \% 3 = 0$).
        -   $i=5$: No match ($5 \% 3 = 2$).
    -   Final result: The minimum of any matches found is `1`.
    -   Schedule sensitivity:
        -   If Worker 1 updates `best` to `1` before Worker 0 updates it to `4`, `best` becomes `1`.
        -   If Worker 0 updates `best` to `4` first, Worker 1 then sees `4`, compares `1 < 4`, updates `best` to `1`.
        -   Since the mutex ensures mutual exclusion, the final value is always `1`. The "lost work" or "missed wakeup" concerns are mitigated by the Mutex. No Condvar is needed because there is no conditional wait; it's a busy search.

4.  **General Correctness**:
    -   **Lost Work**: None. Every valid index in the worker's stride is visited.
    -   **Missed Wakeups**: Not applicable (no Condvars used).
    -   **Deadlock**: Only one Mutex is used, so no lock ordering issues. `join()` waits for thread completion, preventing premature reads.
    -   **Zero Work**: Handled correctly by loop bounds.
    -   **Full/Empty Queue**: Not applicable (no queue structure).

5.  **Loom/Shuttle Reasoning**:
    -   Shuttle models atomics as SeqCst. The Mutex operations in Rust (and simulated in Loom) provide sequential consistency for the shared `best` variable.
    -   We do not need weaker orderings because the correctness relies on the atomicity of the read-compare-write cycle, which is guaranteed by the Mutex.
    -   Treating checker results as bounded observations: The harness verifies specific inputs. The plan ensures general correctness for all $0 \le n \le 8$.
