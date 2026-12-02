## Rust interface

```rust
pub fn compute(input: u8) -> Vec<i64> {
    // Returns a vector of exactly 3 elements:
    // [worker_0_observed_value, worker_1_observed_value, total_initialization_count]
}
```

**Caller Responsibilities:**
*   **Main/CLI**: Validate `input` is in range `0..=8`. Call `compute(input)`. Print the result as space-separated integers. Exit 0 on success. Print "invalid" to stdout and exit 0 on validation failure.
*   **Worker Logic**: Encapsulated entirely within `compute`. Two threads are spawned. They share a `Mutex<Option<i64>>` for the cache and an `AtomicUsize` (or Mutex-protected usize) for the initialization count. The contract requires "one worker initializes it" using lazy initialization semantics equivalent to `pthread_once`.

**Component Allocation:**
*   **Parsing/Validation**: Outside `compute`, in the CLI wrapper.
*   **Computation**: Inside `compute`.
*   **Synchronization**: `std::sync::Mutex` and `std::sync::OnceLock` (or `std::sync::Once`) inside `compute`.
*   **Output**: In the CLI wrapper, after `compute` returns.

## Observable behavior

**Input:**
*   Source: Single integer from stdin.
*   Format: Decimal integer. The C code uses `%2d`, limiting parsing to 2 digits but not strictly enforcing length if valid. However, the range check `n < 0 || n > 8` is explicit.
*   Valid Range: `0` through `8`.
*   Invalid Input: Any non-integer parse failure, or integer outside `[0, 8]`.

**Output (Success):**
*   Format: Three space-separated integers on a single line.
*   Values:
    *   `val0`: The cached value observed by worker 0 (`5 + input^2`).
    *   `val1`: The cached value observed by worker 1 (`5 + input^2`).
    *   `count`: Always `1` because `pthread_once` guarantees initialization happens exactly once, even though two workers try to initialize.
*   Example for `input=0`: `"5 5 1"`
*   Example for `input=8`: `"69 69 1"`

**Output (Failure/Invalid):**
*   Format: Literal string `"invalid"` on stdout.
*   Exit Status: `0`. Note the C code explicitly returns `0` even on invalid input (`return 0;`). This is a specific quirk of the contract/C source.

**Exit Status:**
*   `0`: Always. The C code never exits with failure (`EXIT_FAILURE`) unless `pthread_create` or `pthread_join` fails, which is treated as a runtime error in the harness context but the Rust contract implies a pure functional wrapper for valid inputs. For the purpose of translation, we assume thread creation/joining succeeds in a standard environment. If it fails, panic is appropriate in Rust.

## Step-by-step implementation

1.  **CLI Validation (Outside `compute`)**
    *   Read a line from stdin.
    *   Parse as integer. If parse fails or value `< 0` or `> 8`, print `"invalid\n"` and exit with code 0.
    *   Cast to `u8`.

2.  **Inside `compute(input: u8)`**
    *   **State Setup**:
        *   Create a shared `Mutex<Option<i64>>` for the cache. Initialize with `None`.
        *   Create an `AtomicUsize` or `Mutex<usize>` for `initializations`. Let's use `AtomicUsize` for simplicity, initialized to `0`. Alternatively, use a `Mutex<usize>` if strict synchronization with the Mutex is preferred, but atomic is sufficient here as increments are simple. The C code uses a global static `initializations`, which is thread-safe in C due to the nature of `pthread_once`? No, `initializations` increment is *inside* `initialize`. Since `initialize` is called exactly once by `pthread_once`, the increment is safe from race conditions regarding "who writes first", but if multiple threads could enter `initialize` concurrently (which they can't with `pthread_once`), it would be unsafe. In Rust, we must ensure only one increments.
        *   Better approach to match C's `initializations` variable: Use a `Mutex<usize>` wrapped in the same struct or separate. However, since `pthread_once` ensures single execution, an atomic increment is safe and matches the "exactly once" semantic if done inside the `Once` closure.
    *   **Once Mechanism**:
        *   Create a `std::sync::Once` (or `OnceLock` for value + side effect).
        *   We need to track the count separately. Let's use `Mutex<(Option<i64>, usize)>`? No, the C code separates cache and count.
        *   Let's use `Mutex<Option<i64>>` for cache.
        *   Let's use `AtomicUsize` for count.
        *   Create `Once`.
    *   **Worker Function (Closure)**:
        *   Capture references to `Once`, `Mutex<Option<i64>>`, and `AtomicUsize`.
        *   Inside closure:
            1.  Call `once.call_once(|| { ... })`.
            2.  In the closure passed to `call_once`:
                *   Calculate `value = 5 + (input as i64) * (input as i64)`.
                *   Acquire lock on cache Mutex, insert `Some(value)`, or use `Mutex::get_mut`? `Mutex::lock()` returns a guard.
                *   Actually, to avoid holding locks too long or complex nesting, let's store the computed value in a local variable first if possible? No, we must write to shared state.
                *   Wait, `pthread_once` guarantees the function runs once. We can compute the value inside the closure and write it to the cache.
                *   Also increment the `initializations` atomic counter by 1 inside the closure.
            3.  After `call_once`, read the cache value from the Mutex (lock, unwrap or expect). Since it must be initialized now, `expect("cache not init")` is safe.
            4.   return the observed value (`i64`).
    *   **Thread Spawning**:
        *   Create `input_u8` and move into threads? Or share references. The input is constant for both. We can clone the `Arc`s or pass immutable references if lifetimes permit (they won't easily across threads without `static` or `'static` bound). Use `Arc<Mutex<...>>` and `Arc<AtomicUsize>` and `Arc<Once>`.
        *   Spawn Thread 0.
        *   Spawn Thread 1.
    *   **Joining**:
        *   Join Thread 0, get `val0`.
        *   Join Thread 1, get `val1`.
    *   **Result Construction**:
        *   Read final `initializations` count from the AtomicUsize (it should be 1).
        *   Return `vec![val0, val1, count as i64]`.

**Pseudocode for Worker Logic:**

```rust
use std::sync::{Arc, Mutex, Once};
use std::sync::atomic::{AtomicUsize, Ordering};

// In compute(input: u8)
let cache = Arc::new(Mutex::new(None));
let count = Arc::new(AtomicUsize::new(0));
let once = Arc::new(Once::new());

let input_val = input as i64;
let computed_cache_value = 5 + input_val * input_val;

let mut handles = vec![];

for _ in 0..2 {
    let c_clone = cache.clone();
    let o_clone = once.clone();
    let cnt_clone = count.clone();
    
    // Note: We pass computed_cache_value by move or copy (i64 is Copy)
    let cached_val = computed_cache_value; 

    handles.push(std::thread::spawn(move || {
        o_clone.call_once(|| {
            // Only one thread enters here
            let mut guard = c_clone.lock().unwrap();
            *guard = Some(cached_val);
            
            cnt_clone.fetch_add(1, Ordering::SeqCst);
        });
        
        let final_val = c_clone.lock().unwrap().expect("Cache should be initialized").unwrap();
        final_val
    }));
}

let val0 = handles[0].join().unwrap(); // Expect no panic from join
let val1 = handles[1].join().unwrap();
let init_count = count.load(Ordering::SeqCst) as i64;

vec![val0, val1, init_count]
```

**Note on C `initializations`**: In C, `initializations` is incremented inside `initialize`. `pthread_once` ensures `initialize` runs once. So `initializations` will be 1. If multiple threads called `initialize` (hypothetically), it would race. Rust's `Once` prevents this.

**Order of Arithmetic/Conversions:**
1.  `input` (u8) cast to `i64`.
2.  Multiplication `(input * input)`.
3.  Addition `5 + result`.
4.  Storage in `Mutex<Option<i64>>`.

## Rust ownership and safety decisions

**C Pointers/Allocations:**
*   C uses stack-allocated `struct state`, `struct job[2]`, and `pthread_t[2]`.
*   `cache` and `initializations` are static global variables.
*   In Rust, we use `Arc` for shared ownership across thread boundaries. `Arc<Mutex<Option<i64>>>` handles the cache. `Arc<AtomicUsize>` or `Mutex<usize>` handles the count.

**Initialization Rules:**
*   C: `PTHREAD_ONCE_INIT` static initializer.
*   Rust: `Once::new()` constructor.

**Missing/Invalid State Representation:**
*   The contract implies valid input (0-8). If `compute` is called with invalid input by a verifier, the CLI wrapper handles it before calling `compute`. Inside `compute`, we assume valid `u8`.
*   Cache not initialized: `Mutex::lock().unwrap()` on `None`? No, `call_once` ensures it's set. We use `.expect()` if we read after `call_once` returns (which implies the closure ran) or inside the thread after `call_once` completes. Since `call_once` blocks until the closure finishes, reading after `call_once` is safe regarding initialization order *within that thread*. However, another thread might not have initialized it yet. But in our case, each thread calls `call_once`, waits for it to complete (which includes any other prior init), and then reads. Since there are only 2 threads and they run concurrently, one will likely win the race to `call_once`. The other will block until the first finishes. Thus, when the second thread exits `call_once`, the cache is definitely set.

**Safe Rust Types:**
*   `std::sync::Mutex`
*   `std::sync::Once`
*   `std::sync::atomic::AtomicUsize`
*   `std::sync::Arc`
*   `std::thread::JoinHandle`

**Bounds/Signed Conversions:**
*   `input: u8` is cast to `i64` before squaring to prevent overflow (though `u8 * u8` fits in `u16`, and we want `i64` output).
*   `5 + ...` results in `i64`.

## Boundary cases and verification

**Representative Inputs:**
1.  **Input: `0`**
    *   Calculation: `5 + 0*0 = 5`.
    *   Expected Output: `5 5 1`.
    *   Branch: `n >= 0 && n <= 8`. Cache init value 5.
2.  **Input: `8`**
    *   Calculation: `5 + 8*8 = 69`.
    *   Expected Output: `69 69 1`.
    *   Branch: Max valid input.
3.  **Input: `4`**
    *   Calculation: `5 + 16 = 21`.
    *   Expected Output: `21 21 1`.
    *   Branch: Middle value.
4.  **Input: `-1` (via CLI)**
    *   Expected Output: `invalid`.
    *   Exit: 0.
5.  **Input: `9` (via CLI)**
    *   Expected Output: `invalid`.
    *   Exit: 0.
6.  **Input: `abc` (Parse Fail)**
    *   Expected Output: `invalid`.
    *   Exit: 0.

**Properties to Check:**
*   **Invariant**: `worker_0_observed_value == worker_1_observed_value`. Both must equal `5 + input^2`.
*   **Invariant**: `total_initialization_count == 1`. Regardless of scheduling, only one initialization occurs.
*   **Determinism**: The values returned are deterministic based on input. The order of workers (0 vs 1) is fixed by spawn order in the loop, so `val0` always corresponds to the first spawned thread and `val1` to the second. Since they see the same cache value, order doesn't affect the *values*, but affects which thread did what if we printed IDs. The contract only asks for values and count.
*   **Concurrency**: Verify that `initializations` is exactly 1 even under high contention. Use a test harness that runs `compute` in a loop with different inputs or stress tests if necessary, but the logic guarantees it.
