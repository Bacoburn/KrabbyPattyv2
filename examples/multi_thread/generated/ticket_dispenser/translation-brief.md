## Interface and CLI

**Signature:** `pub fn compute(input: u8) -> Vec<i64>`

**Input Validation:**
- Valid inputs are integers `0` through `8`.
- If the input is outside this range, the CLI must print `invalid` to stdout followed by a newline.

**Output Format:**
- On valid input, `compute` returns a `Vec<i64>` of length 3.
- The CLI prints these three values separated by single spaces, terminated by a single newline.
- Example for input `1`: `1 2 3\n`.

**Ordering Guarantee:**
- Although the C program sorts the tickets before printing to ensure deterministic output regardless of thread scheduling, the Rust implementation must guarantee this sorted order in the return value of `compute`. The caller (`main`) prints them in the returned vector's order. This ensures consistent test harness verification and user expectation.

## Shared state and worker ownership

**Data Structures and Imports:**
- All synchronization primitives are routed through `sync` and threads through `thread` as specified by the `#[cfg(test)]` / `#[cfg(not(test))]` imports.
- **Atomic Counter:** Represents `state.next`. Type: `sync::atomic::AtomicI64`. Initialized to `i64::from(input)`. Wrapped in an `Arc` for shared ownership.
- **Result Storage:** Each worker needs a place to store its claimed ticket. To avoid `Mutex` overhead for simple storage accessible only by the owner or during join, we can use `sync::atomic::AtomicI64` (initialized to 0) or `std::cell::UnsafeCell` if strictly single-threaded access post-spawn. However, given the requirement for safe Rust and simplicity, using a `Vec<sync::Arc<sync::atomic::AtomicI64>>` is robust. Alternatively, since the C code stores `ticket` in the `job` struct which is passed by pointer to the thread, we can mimic this with an `Arc<Mutex<i64>>` or just `AtomicI64`. Given the worker only writes once, `AtomicI64` initialized to 0 is sufficient and safe. Let's use `Vec<sync::Arc<sync::atomic::AtomicI64>>` for the results to maintain consistency with shared state patterns in Rust concurrency, ensuring visibility across threads without explicit mutexes for the result slots (since each slot belongs to one thread).
- **Workers:** Three `thread::JoinHandle`s.

**Worker Count:**
- Exactly 3 workers (`WORKERS = 3`) for all valid inputs including `0`.

**Ownership Flow:**
1.  **Caller Thread:** Holds the initial state (the atomic counter). Spawns 3 workers. Holds references to the result containers (Arc<AtomicI64>).
2.  **Worker Closure Capture:**
    -   `Arc<AtomicI64>`: The shared ticket dispenser (`next`). Cloned for each worker.
    -   `Arc<AtomicI64>`: The slot where the worker writes its result. Unique to each worker.
3.  **Result Collection:** After joining, the caller reads the values from the result containers.

**Type Mapping:**
- `struct state *state`: `sync::Arc<sync::atomic::AtomicI64>`
- `int ticket` (in job): Stored in a separate `sync::Arc<sync::atomic::AtomicI64>` initialized to 0 for each worker.
- `tickets[]`: `Vec<i64>` constructed by reading the three result Arcs.

## Step-by-step implementation

1.  **Initialization:**
    -   Create `dispenser` as `sync::Arc::new(sync::atomic::AtomicI64::new(i64::from(input)))`.
    -   Create `results` as a vector of 3 elements: `[sync::Arc<sync::atomic::AtomicI64>::new(0i64), ...]`.

2.  **Spawning Workers:**
    -   Iterate `i` from 0 to 2.
    -   Clone `dispenser` (`Arc::clone(&dispenser)`).
    -   Get the result slot for this worker: `result_slot = Arc::clone(&results[i])`.
    -   Spawn thread: `thread::spawn(move || { ... })`.

3.  **Worker Algorithm (Pseudocode):**
    ```rust
    // Inside worker closure
    // 1. Atomically fetch and increment the global ticket counter.
    //    The C code uses memory_order_relaxed. In Rust, we use AcquireRelease or SeqCst depending on constraints.
    //    Contract says preserve weaker orderings from contract but Shuttle models as SeqCst.
    //    atomic_fetch_add_explicit with relaxed maps to fetch_add(Ordering::Relaxed).
    let ticket = dispenser.fetch_add(1, sync::atomic::Ordering::Relaxed);

    // 2. Store the ticket in the worker's specific result slot.
    //    This needs to be visible to the main thread after join.
    //    Since we join immediately and don't use other synchronization for this value,
    //    a store with Ordering::Release (or SeqCst) is required to ensure visibility
    //    or rely on the join point providing the necessary happens-before semantics.
    //    Actually, thread::join provides a full memory barrier/synchronizes-with relation.
    //    So a simple Store (Relaxed) into the Arc'd AtomicI64 is safe because the Join
    //    acts as a Release for the writing thread and Acquire for the reading thread.
    result_slot.store(ticket, sync::atomic::Ordering::Release);
    ```

4.  **Joining:**
    -   Collect all `JoinHandle`s into a `Vec<thread::JoinHandle<()>>`.
    -   Iterate through handles and call `.join().unwrap()` on each. This blocks until all workers complete. The join operation synchronizes the worker's writes to the `result_slot` Arcs with the main thread.

5.  **Processing Results:**
    -   Create a mutable `Vec<i64>` from the results by reading each `Arc`:
        ```rust
        let mut tickets: Vec<i64> = results.iter().map(|r| r.load(sync::atomic::Ordering::Relaxed)).collect();
        ```
    -   Sort `tickets` in ascending order to match the C program's bubble sort behavior and deterministic output requirement.

6.  **Returning:**
    -   Return the sorted `Vec<i64>`.

**Atomic Ordering Justification:**
-   `fetch_add(..., Relaxed)`: The C source uses `memory_order_relaxed` for the counter. This is safe because the values themselves are unique due to atomicity, and their specific order doesn't affect correctness of the set of values {n, n+1, n+2}, only that they are distinct consecutive integers.
-   Store to result slot: The `thread::join()` provides the necessary synchronization. The write to the AtomicI64 in the worker happens-before the join returns in the main thread. Therefore, Relaxed stores are technically sufficient if we rely on Join's sync point, but using `Release` on store and `Acquire` (or default) on load is safer practice for data passing across threads. However, since `join()` ensures the writer has completed, the loads after join see all writes made before the join. We will use `Ordering::Relaxed` for simplicity if confirmed safe by Rust's memory model regarding `Join`, but typically `SeqCst` or `Release` is used to be explicit. Given the prompt asks to preserve weaker orderings where possible, we keep the dispenser as Relaxed. For the result slots, standard practice in "passing data via shared atomic" without other locks suggests that Join acts as the fence. We will use `Relaxed` for storage and loading post-join for maximum performance parity with the intent of "simple sharing", acknowledging Join provides the sync.

**Interleavings & Safety:**
-   **Concurrent Access to `dispenser`:** Multiple workers call `fetch_add` concurrently. Atomicity ensures each returns a unique value from the sequence starting at `input`. No data race occurs because it's an atomic operation.
-   **Visibility of Results:** The join handle ensures that once `join()` returns, the main thread can safely read the result slots without synchronization primitives other than the join itself.

## Verification cases

**Harness Checks:**
The harness calls `verify(input)` for inputs `[0, 1, 3]`. It asserts `compute(input) == [n, n+1, n+2]`.

**Schedule-Sensitive Cases:**
1.  **Zero Work (`input = 0`):**
    -   Workers fetch 0, 1, 2.
    -   Sorted output: `0 1 2`.
    -   Safety: Even with input 0, atomic operations are valid. No underflow or invalid state because types are signed integers (`i64`).

2.  **Full/Empty Queue (N/A for this specific algorithm):**
    -   This is a producer-like pattern where "queue" is the counter space. There is no fixed-size buffer. The "full" condition never triggers because there is no upper limit on the integer counter in this context.

3.  **Closure while worker waits (N/A):**
    -   Workers do not wait on CondVars. They perform a single atomic operation and exit. There is no blocking/waiting phase where closure of a barrier or event would matter.

4.  **Late Arrival at Barrier (N/A):**
    -   No barriers are used. Synchronization is strictly via Join.

**Prevention of Errors:**
-   **Lost Work:** The atomic `fetch_add` guarantees that no two workers receive the same ticket number. The counter increments exactly once per worker.
-   **Missed Wakeups:** Not applicable as there are no Condition Variables or event loops waiting for specific signals. Join handles block until termination.
-   **Deadlock:** No lock ordering is required (no `Mutex`). Only atomic operations and thread joins, which cannot deadlock in this linear structure (all threads finish, main joins them all).

**Shuttle/Loom Reasoning:**
-   Shuttle models atomic operations as Sequentially Consistent (`SeqCst`) by default for safety in testing. The Rust code uses `Relaxed` for the counter to preserve the C contract's intent of minimal synchronization. In production (std), this is safe. In test builds using Shuttle, the stricter model ensures that even if the scheduler reorders instructions in ways standard relaxed semantics might allow theoretically, the atomic guarantee holds. The logic relies on the *atomicity* and *total order* of fetch_add operations, which both Relaxed atomics and SeqCst provide (Relaxed preserves program order per thread and global total order for the specific atomic variable).
-   The harness verifies the set `{n, n+1, n+2}`. Since `fetch_add` is linearizable, the set of values returned will always be exactly these three integers, regardless of interleaving. Sorting ensures deterministic assertion.
