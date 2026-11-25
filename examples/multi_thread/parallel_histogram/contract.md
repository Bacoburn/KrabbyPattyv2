# Parallel histogram

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Assign the even and odd indices below input to separate workers. Each worker
counts its indices by remainder modulo three. Add the worker histograms and
return the three bins.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
