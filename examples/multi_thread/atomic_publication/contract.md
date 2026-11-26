# Atomic publication

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Initialize an atomic payload to minus one and an atomic flag to false. Have
one worker write 50 plus input to the payload with relaxed ordering, then
publish the flag with release ordering. The other reads the flag once with
acquire ordering. If the flag is false, the reader records 1 immediately.
If the flag is true, the reader reads the payload with relaxed ordering and
records 1 if it equals 50 plus input, or 0 if it differs. After joining both
workers, return the final payload and the reader's recorded value. Both a
reader that runs before publication and a reader that sees the correct
payload produce `[50 + input, 1]`.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
