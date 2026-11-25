# Bounded FIFO

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Spawn a producer and consumer. The producer sends 1 through input into a two-
slot FIFO. Use a mutex and condition variables to wait for data or capacity.
Join both workers and return the items in the order the consumer received
them.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
