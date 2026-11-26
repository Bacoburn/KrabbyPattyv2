# Closing queue

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
The producer enqueues 1 through input and signals closure. The consumer waits
while the queue is empty and open. It drains queued items even if the producer
has closed it. Join the producer and consumer and return the received count
and sum.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
