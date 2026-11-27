Rust interface
Pub fn `compute(input: u8) -> (i64, i64)`. Called by CLI harness. Accepts 0–8. Uses `AtomicI32`/`AtomicBool` with relaxed/release/acquire ordering per spec. Spawn two threads via `std::thread::spawn`. Join explicitly. Return final payload and reader’s recorded validation flag as a tuple.

Observable behavior
Reads one integer from stdin (0–8). Stdout prints `<payload> <valid>` on separate lines? No, contract says return Vec/i64 pair. C prints to stdout. Rust returns values. Exit 0 on success/input rejection. Exit failure only on thread spawn/join fail (unexpected in safe code unless panic). No stderr output for valid cases.

Implementation
Map `atomic_store_explicit(..., relaxed)` to `store(val, Ordering::Relaxed)`. Release store to flag triggers visibility. Acquire load of flag dictates payload read logic. Worker 0 writes 50+input to payload (relaxed), then sets flag true (release). Worker 1 acquires flag; if false, records 1; else reads payload (relaxed) and checks equality. Use `Arc<AtomicI32>` and `Arc<AtomicBool>` shared across threads. Join handles order: must join before returning results to ensure memory visibility of updates in release semantics context? Actually, join ensures all prior stores are visible. Output order fixed by return tuple.

Boundary cases
Input outside 0–8 rejected (C prints "invalid", exits 0; Rust should handle gracefully, perhaps panic or return error, but contract implies harness checks valid inputs). Empty input triggers C's scanf failure, printing "invalid". Truncated reads behave similarly. Overflow: 50+8 fits in i32. No overflow risk. Thread spawn exhaustion is rare but possible; C calls `worker_failed`. Rust should propagate error or panic.
