# Atomic counter

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Use two workers to add one to the same atomic counter on each of their input
iterations. Return the final count after joining both workers.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
