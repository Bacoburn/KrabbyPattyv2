# Mutex total

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Worker zero adds 1 through input and worker one adds the same numbers doubled.
Protect the shared total with a mutex and return one total.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
