# Locked work pool

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Run three workers that claim unprocessed indices below input from a shared
mutex-protected queue or cursor. Release the lock before computing each
square. Collect all worker results and return the squares in index order.
Preserve each claim exactly once.

Spawn all 3 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
