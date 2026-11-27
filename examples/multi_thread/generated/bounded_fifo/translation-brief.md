# Rust interface

**Public Interface:**
*   `pub fn compute(input: u8) -> Vec<i64>`

**Callers:**
*   The main function (CLI handler) invokes `compute` with the parsed input value.

# Observable behavior

**Input/Consumption:**
*   Accepts CLI argument or stdin integer $n$ where $0 \le n \le 8$.
*   Rejects inputs outside this range or non-integer formats by printing "invalid" to stdout and exiting with status 0.

**Output/Exit:**
*   **Success:** Prints integers $1$ through $n$ separated by single spaces on one line, ending with a newline. If $n=0$, prints only a newline (empty string before newline).
*   **Exit Status:** Always 0 for valid inputs or format errors.

# Implementation

**Concurrency & Safety:**
*   **State:** `Mutex<VecDeque<i64>>` wrapped in `Arc`, shared with two `Condvar`s (`not_full`, `not_empty`).
*   **Workers:** Two threads (producer, consumer) spawned per valid input.
*   **Logic:**
    *   Producer loops $1$ to $n$, pushing to deque, waiting on `not_full` if size == 2. Signals `not_ready` after push.
    *   Consumer loops $n$ times, popping from deque, waiting on `not_empty` if empty. Signals `not_full` after pop.
*   **Synchronization:** Use `Condvar::wait_while` to handle spurious wakeups by rechecking queue bounds. Ensure proper mutex guard scoping.
*   **Joining:** Join both threads sequentially. Collect consumer results in a `Vec`.

# Boundary cases

**Critical Scenarios:**
*   **Input 0:** Producer pushes nothing; consumer pops nothing. Returns empty vec, prints newline.
*   **Capacity Overflow:** Ensure producer blocks correctly when deque size reaches 2 before signaling.
*   **Empty Pop:** Ensure consumer blocks correctly when deque is empty before signaling.
*   **Invalid Input:** Non-numeric or $n \notin [0,8]$ must trigger "invalid" output and exit 0, not panic.
