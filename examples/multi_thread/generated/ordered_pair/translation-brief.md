## Interface and CLI

**Signature:** `pub fn compute(input: u8) -> Vec<i64>`

**Accepted Input:** `0` through `8`.
*   Valid: Any byte value in range `[0, 8]`.
*   Invalid: Any byte value `< 0` (not possible for `u8`) or `> 8`, or if parsing fails (handled in `main`).

**CLI Behavior (`main`):**
1.  Parse a single integer from stdin.
2.  If parsing fails or the integer is outside `[0, 8]`, print `invalid\n` to stdout and exit with code 0.
3.  If valid, call `compute(input)`.
4.  Print the resulting `Vec<i64>` elements separated by a single space, followed by a final newline.
    *   Format: `<left_total> <right_total>\n`

**Output Values:**
*   Index 0 (`left_total`): The final value of the "left" counter.
*   Index 1 (`right_total`): The final value of the "right" counter.
*   Order is fixed by the return type `Vec<i64>` index, regardless of worker completion order.

**Derivation of Expected Values:**
*   Initial `left = input`, `right = 2 * input`.
*   Worker 0 (`id=0`): Adds `(0+1)=1` to left, `(2-0)=2` to right per iteration.
*   Worker 1 (`id=1`): Adds `(1+1)=2` to left, `(2-1)=1` to right per iteration.
*   Total added to Left per iteration of loop count `n`: `1 + 2 = 3`.
*   Total added to Right per iteration of loop count `n`: `2 + 1 = 3`.
*   Final Left: `input + 3 * input = 4 * input`.
*   Final Right: `2 * input + 3 * input = 5 * input`.
*   The harness expects `vec![4*n, 5*n]`.

## Shared state and worker ownership

**C Symbol Mapping:**
*   `state.n` (`int`) -> Shared loop count. In Rust, this is owned by the shared state struct but effectively immutable after initialization.
*   `state.left_lock` (`pthread_mutex_t`) -> `sync::Arc<sync::Mutex<i64>>`.
*   `state.right_lock` (`pthread_mutex_t`) -> `sync::Arc<sync::Mutex<i64>>`.
    *   *Note:* The contract requires "separate locks". While we could use a single mutex for the struct, strict mapping to "ordered locks" implying distinct synchronization points for potential future extension or deadlock prevention logic suggests keeping them separate if accessed individually. However, since the critical section always holds both, a single mutex is sufficient and simpler. But the contract explicitly says "Keep separate locks". So we will use two `Mutex<i64>` instances wrapped in Arcs to satisfy "separate locks" constraint conceptually, even if logically redundant for mutual exclusion of just these two vars.
*   `state.left` (`int`) -> Value inside left Mutex. Initial value: `i64::from(input)`.
*   `state.right` (`int`) -> Value inside right Mutex. Initial value: `i64::from(2 * input)`.

**Worker Structure:**
*   **Job (Closure):** Each worker takes ownership of:
    *   `Arc<Mutex<i64>>` for Left Counter.
    *   `Arc<Mutex<i64>>` for Right Counter.
    *   `usize` loop count `n`.
    *   `usize` worker `id` (0 or 1).

**Worker Count:**
*   Always **2** workers, regardless of input value (including 0).
*   Even if `input == 0`, the loop `for i in 0..n` will execute 0 times, but the threads are still spawned and joined as per contract ("Spawn all 2 workers... including zero").

**Runtime Imports:**
```rust
#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};
```

## Step-by-step implementation

1.  **Initialization in `compute`:**
    *   Accept `input: u8`.
    *   Cast to `u64` or `i64` for calculation: `let n = input as i64;`.
    *   Create shared state:
        *   `left_lock: sync::Arc<sync::Mutex<i64>>` initialized with value `n`.
        *   `right_lock: sync::Arc<sync::Mutex<i64>>` initialized with value `2 * n`.
        *   Note: Using separate Arcs allows "separate locks" as required.

    2.  **Spawning Workers:**
        *   Define a helper function or closure structure for the worker logic.
        *   Worker ID 0: `id = 0`. Adds `1` to left, `2` to right.
        *   Worker ID 1: `id = 1`. Adds `2` to left, `1` to right.
        *   Spawn thread 0:
            *   Move clone of `left_lock`, `right_lock`.
            *   Move `n` (loop count).
            *   Move `0` (id).
            *   Store handle in vector.
        *   Spawn thread 1:
            *   Move clone of `left_lock`, `right_lock`.
            *   Move `n`.
            *   Move `1` (id).
            *   Store handle in vector.

    3.  **Worker Algorithm (Inner Loop):**
        For each worker `i`:
        ```rust
        let my_id = id; // 0 or 1
        let add_left = my_id as i64 + 1;
        let add_right = 2 - my_id as i64;

        for _ in 0..n {
            // Acquire locks in fixed order: left then right
            let l_guard = left_lock.lock().unwrap();
            let r_guard = right_lock.lock().unwrap(); // Reaches inside the hold on l_guard? 
                                                       // No, Mutex lock requires exclusive access. 
                                                       // We must drop or nest carefully.
            
            // Standard pattern for multiple locks:
            // 1. Lock Left.
            // 2. Lock Right.
            // 3. Update.
            // 4. Unlock Right (implicit on drop).
            // 5. Unlock Left (implicit on drop).
            
            // Since MutexGuard holds the lock until dropped, we nest or use separate guards.
            let mut l_val = *l_guard; 
            // Cannot mutate through l_guard if we also want to lock right while holding it?
            // Actually, we can hold the first lock, acquire the second, then modify via interior mutability or re-binding if not moving out.
            // But Mutex<i64> is simple. We need &mut i64.
            
            // Correct sequence for two distinct mutexes:
            let mut l_guard = left_lock.lock().unwrap();
            let r_guard = right_lock.lock().unwrap(); 
            
            // Now we have both. We can update.
            // Note: l_guard is a Guard<&mut i64>. We can deref mut it.
            *l_guard += add_left;
            *r_guard.as_ref() += add_right; 
            // Wait, r_guard is also a MutexGuard.
            
            // Actually, simpler logic with separate mutexes:
            let mut left_lock = left_lock.lock().unwrap();
            let mut right_lock = right_lock.lock().unwrap();
            
            *left_lock += add_left;
            *right_lock += add_right;
            
            // Locks dropped here automatically.
        }
        ```
        *   **Critical Detail:** `sync::Mutex` guards must be acquired in the same order (`left` then `right`) to prevent deadlock. The code above does exactly this.

    4.  **Joining Workers:**
        *   Iterate over the vector of `thread::JoinHandle`.
        *   Call `.join().unwrap()` for each handle.
        *   If join fails, panic (equivalent to `worker_failed` in C).

    5.  **Returning Result:**
        *   After joining, read final values from the mutexes? 
        *   No, the workers updated the *shared* Arc<Mutex>. We need to retrieve the final values.
        *   Since the Mutex is still held by the Arcs passed into compute, we must lock them again to read the final value, OR pass the initial values out and have workers return deltas (too complex for "separate locks" requirement which implies shared state).
        *   Better approach: Read from the mutexes after join.
        ```rust
        let left_val = *left_lock.lock().unwrap();
        let right_val = *right_lock.lock().unwrap();
        vec![left_val, right_val]
        ```

    6.  **Concurrency Safety & Ordering:**
        *   `Mutex` provides mutual exclusion. No atomics ordering issues for the mutexes themselves.
        *   The contract mentions "atomics" in the prompt instructions, but the C code uses `pthread_mutex_t`. Rust `sync::Mutex` is the correct abstraction.
        *   If atomics were used (e.g., for a flag), we'd need `SeqCst`. Here, Mutex guards handle memory visibility implicitly.
        *   **Interleavings:** The lock order `Left -> Right` ensures that no thread can acquire Right while waiting for Left in a reverse configuration. Since there are only two workers and they both use the same order, deadlock is impossible.

## Verification cases

**Harness Logic:**
*   Calls `compute(input)` for `input` in `[0, 1, 3]`.
*   Asserts result equals `vec![4 * input as i64, 5 * input as i64]`.

**Schedule-Sensitive Cases:**

1.  **Zero Work (`input = 0`):**
    *   Workers spawn. Loop `0..0` does not execute.
    *   Locks are never acquired inside the loop.
    *   Join returns immediately.
    *   Final values read from mutexes: Left=`0`, Right=`0`.
    *   Expected: `4*0=0`, `5*0=0`. **Pass.**
    *   Verification ensures threads are correctly spawned and joined even with no iterations.

2.  **Single Iteration (`input = 1`):**
    *   Both workers attempt to run the loop once.
    *   Race: Which worker acquires `left_lock` first?
        *   Case A: Worker 0 gets Left, then Right. Updates L+=1, R+=2. Drops Right, drops Left. Worker 1 gets Left, then Right. Updates L+=2, R+=1.
        *   Case B: Worker 1 gets Left, then Right. Updates L+=2, R+=1. Drops Right, drops Left. Worker 0 gets Left, then Right. Updates L+=1, R+=2.
    *   In both cases, total added to Left is `1+2=3`. Total added to Right is `2+1=3`.
    *   Initial: L=1, R=2. Final: L=4, R=5.
    *   Verification ensures **atomicity of the pair update** per iteration relative to other workers' view? No, it ensures **commutativity** of the additions. Since addition is commutative and associative, and locks ensure mutual exclusion, the final sum is deterministic regardless of schedule.

3.  **Multiple Iterations (`input = 3`):**
    *   Workers alternate access to the mutexes.
    *   The "Ordered Locks" constraint prevents deadlock.
    *   Verification under Shuttle/Loom checks if any interleaving leads to incorrect final values (impossible here due to commutativity) or deadlock (impossible here due to lock ordering).

4.  **Full/Empty Queue / Barrier:**
    *   Not applicable as there is no channel/barrier, just simple shared memory with locks.

**How Steps Prevent Issues:**
*   **Lost Work:** Covered by ensuring the loop runs `n` times for each worker and increments are not lost due to lack of synchronization (Mutex ensures exclusive access).
*   **Missed Wakeups:** Not applicable (no Condvars used in final algorithm, just Mutexes). If Condvars were used, `notify_all` or `notify_one` would be critical. Here, simple locking suffices.
*   **Deadlock:** Prevented by strictly acquiring `left_lock` before `right_lock` in both workers. The invariant $A < B$ in lock hierarchy is maintained.
