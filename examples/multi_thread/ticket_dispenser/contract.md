# Ticket dispenser

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Start the atomic ticket counter at input. Each of three workers claims one old
value with an atomic read-modify-write and returns it. Join and sort the three
tickets before returning them.

Spawn all 3 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
