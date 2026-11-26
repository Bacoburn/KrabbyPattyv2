# Split sum

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Partition the integers from zero up to input into two disjoint slices. Each
worker returns its subtotal. Join the workers and return a single combined
total.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
