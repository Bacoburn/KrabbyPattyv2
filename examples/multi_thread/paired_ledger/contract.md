# Paired ledger

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Start with input credits. Each of two workers attempts input withdrawals of
one credit. Hold one mutex across the balance check and both state updates.
Return remaining credits and the number of successful withdrawals after
joining.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
