# Ordered locks

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Start the left counter at input and the right counter at twice input. Worker
zero adds one to left and two to right on each iteration. Worker one adds two
to left and one to right. Keep separate locks and acquire left before right in
both workers. After joining, return both totals.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
