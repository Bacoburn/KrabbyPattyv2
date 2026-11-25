# Min/max reduction

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Split the sequence 5 minus twice the index for indices below input between two
workers. Each returns its local extrema. Return an empty vector for no values
or return the combined minimum and maximum.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
