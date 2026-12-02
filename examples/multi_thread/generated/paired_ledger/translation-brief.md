## Rust interface

The contract exposes a single public helper function that drives the logic. The CLI wrapper is secondary but must adhere to strict input bounds.

**Public API:**
```rust
/// Computes the remaining credits and total successful withdrawals for `credits`
/// distributed among 2 competing workers.
///
/// Precondition: `0 <= credits <= 8`.
pub fn compute(credits: u8) -> Vec<i64>;
```

**Call Sites & Responsibilities:**
1.  **CLI (`main`)**: Parses stdin, validates bounds `[0, 8]`, calls `compute()`, and formats output. Handles invalid input by printing `"invalid"` to stdout and exiting with status `0`.
2.  **`compute`**: Instantiates shared state, spawns exactly 2 worker tasks/threads, synchronizes them, and returns the result as a `Vec<i64>` containing `[remaining_balance, total_successful_withdrawals]`.

## Observable behavior

**Input Consumption:**
-   Reads from stdin using formatted input logic equivalent to C's `scanf("%2d", &n)`.
-   **Valid Range:** Integers $0$ through $8$.
-   **Invalid Input:** Any non-integer sequence, out-of-range integers (e.g., `-1`, `9`), or partial matches that fail parsing.
-   **EOF/Empty:** If no integer is provided, parsing fails $\rightarrow$ invalid.

**Output Rules:**
-   **Success Case (`0 <= n <= 8`)**: Prints `<balance> <successful>` followed by a newline to `stdout`. Exit status `0`.
    -   *Determinism Note*: Because two workers compete for the same mutex with no interleaving guarantees on *who* gets the lock first when it's free, the final `successful` count is deterministic only if we assume standard fairness or total consumption. However, in this specific logic:
        -   Total attempts = $2 \times n$.
        -   Each attempt consumes 1 credit if available.
        -   Since they use a mutex to check-and-decrement atomically, the final state is deterministic regarding totals:
            -   If `credits` == `n`: Workers will drain all credits. `balance` = 0. `successful` = `2 * n`? No. The loop runs `state->n` times per worker. Total attempts = $2n$. Credits available = $n$. Once credits hit 0, subsequent attempts fail.
            -   Therefore: `successful` count depends on who acquires the lock for the last credit. But wait, the C code increments `successful` *only if* `balance > 0`.
            -   If `credits` > 0: The first worker to grab the last credit gets `successful++`, and balance becomes 0. All subsequent attempts see balance 0.
            -   Result is deterministic: `balance` will be `max(0, n - successful_attempts_that_succeeded)`. Actually, since `balance` starts at `n` and decrements only when `>0`, the final `balance` is simply `n - successful_count`.
            -   Is `successful_count` deterministic? No. It depends on thread scheduling interleaving. Two threads race for every credit. The last credit will be taken by one thread. The others fail. So `successful` is exactly equal to the number of unique credits extracted. Since there are `n` credits, **`successful` will always be exactly `n`** (assuming `n > 0`). If `n=0`, `successful` is 0.
            -   Wait, look at the loop: `for (int i = 0; i < state->n; ++i)`. Each worker tries `n` times.
            -   If `n=1`: Worker A takes credit (bal=0, succ=1). Worker B finds bal=0 (succ=1). Result: `0 1`.
            -   If `n=2`: W1 takes (bal=1, s=1), W2 takes (bal=0, s=2). Order varies, but both credits are taken. Result: `0 2`.
            -   **Conclusion**: For any valid $n \in [1, 8]$, `balance` is always 0 and `successful` is always $n$. For $n=0$, `balance` is 0 and `successful` is 0.
-   **Invalid Case**: Prints `"invalid"` to `stdout`. Exit status `0`.

## Step-by-step implementation

1.  **Input Parsing (in CLI)**:
    -   Read stdin into a buffer/string.
    -   Parse integer. If parsing fails or value `< 0` or `> 8`, print `"invalid"` and exit(0).

2.  **State Initialization (`compute`)**:
    -   Create shared state structure holding:
        -   `n: u8`: The number of credits (initially equals input).
        -   `balance: AtomicI64` or `Mutex<i64>`: Initially `n`.
        -   `successful: AtomicI64` or `Mutex<i64>`: Initially 0.
        -   `lock: Mutex<()>`: The contract specifies "Hold one mutex across the balance check and both state updates." Using a standard `std::sync::Mutex` is required to serialize the critical section.

3.  **Worker Spawn**:
    -   Create exactly **2** worker threads/tasks.
    -   Pass a closure or function that receives a clone/ref of the shared state.
    -   **Critical Section Logic (inside each worker loop)**:
        ```rust
        for _ in 0..n {
            let mut guard = lock.lock().unwrap(); // Precondition: Lock acquired
            if *balance > 0 {
                *balance -= 1;
                *successful += 1;
            }
            // Guard dropped here, releasing mutex
        }
        ```

4.  **Synchronization & Join**:
    -   Wait for both workers to complete (`JoinHandle::join`).
    -   If a thread panics (rare in this logic unless stack overflow or unwraps fail), propagate panic or handle as failure per contract? Contract doesn't specify panic handling, so standard `unwrap()` on join is acceptable for "worker failed" equivalent in safe Rust.

5.  **Output Construction**:
    -   Extract final `balance` and `successful`.
    -   Return `vec![*balance, *successful]`.

6.  **CLI Output**:
    -   Print the two integers separated by space.

## Rust ownership and safety decisions

1.  **Concurrency Model**:
    -   Use `std::thread::spawn` for true parallelism matching C's pthreads.
    -   Shared state must be wrapped in a `Mutex<T>` because the contract explicitly requires holding one mutex across check-and-update. `AtomicI64` alone is insufficient because the condition `if balance > 0` followed by decrement is not atomic without the lock (check-then-act race).

2.  **Types**:
    -   `balance`: `i64`. Why? C uses `int`. Return type is `Vec<i64>`. Although input is `u8`, arithmetic in C was `int` (usually 32-bit). Using `i64` ensures width compatibility and prevents overflow in intermediate calculations if logic changes, though `u8` suffices for storage. The contract specifies output as `Vec<i64>`, so internal state should match or cast easily.
    -   `successful`: `i64`. C `int`.
    -   `n` (loop bound): `u8` passed in, but loop count is `usize` or `u32` depending on platform? In Rust, `0..n` where `n: u8` requires casting to `usize` for the range: `(0..(n as usize))`.

3.  **Safety & Ownership**:
    -   Move `Arc<Mutex<State>>` into each thread closure. `Arc` handles reference counting across threads; `Mutex` handles interior mutability.
    -   No raw pointers. No manual allocation/deallocation.
    -   The `lock` is held briefly per loop iteration. This matches the C behavior exactly.

4.  **Bounds & Conversion**:
    -   Input `u8` is validated in CLI. Inside `compute`, assume valid `[0,8]`.
    -   Casting `n: u8` to `usize` for iterator bounds.

## Boundary cases and verification

1.  **Input: 0**
    -   Loop range `(0..0)` executes 0 times for both workers.
    -   Result: `balance=0`, `successful=0`.
    -   Output: `0 0`.
2.  **Input: 8 (Max)**
    -   Each worker loops 8 times. Total 16 attempts on 8 credits.
    -   Deterministic outcome due to logic: All 8 credits consumed.
    -   Result: `balance=0`, `successful=8`.
    -   Output: `0 8`.
3.  **Input: 1**
    -   Worker A takes credit (bal=0, succ=1). Worker B sees bal=0.
    -   Result: `balance=0`, `successful=1`.
    -   Output: `0 1`.
4.  **Input: -1 or 9**
    -   CLI parsing fails or range check fails.
    -   Stdout: `invalid`. Exit code: 0.
5.  **Empty Input / Non-integer**
    -   Parsing fails.
    -   Stdout: `invalid`. Exit code: 0.
6.  **Verification Property**:
    -   For all valid $n$, `balance + successful == n` is **false**. Actually, `balance` starts at `n` and decreases by 1 for each success. So `balance + successful == n` holds true throughout execution and at the end.
    -   The harness should verify that `successful == n` and `balance == 0` for all $n \in [1, 8]$, and `successful == 0`, `balance == 0` for $n=0$.

Note on Determinism: The C code's behavior regarding *which* thread increments is nondeterministic, but the *aggregate* result (`successful`) is deterministic ($n$) because every credit that exists is claimed by exactly one thread before being set to 0.
