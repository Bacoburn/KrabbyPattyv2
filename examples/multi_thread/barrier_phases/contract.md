# Barrier phases

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Have two workers contribute input and input plus one. Rendezvous before either
reads the total. Implement the one-shot barrier with a Mutex and Condvar from
the runtime shim. Protect the accumulated total and arrival count, wait for
both arrivals in a loop, and wake both workers. Return both observed totals in
worker order.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
