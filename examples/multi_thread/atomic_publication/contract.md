# Atomic publication

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Initialize an atomic payload to minus one and an atomic flag to false. Have
one worker write 50 plus input to the payload with relaxed ordering, then
publish the flag with release ordering. The other reads the flag once with
acquire ordering. When it observes publication, it must observe the payload.
Return the final payload and an observation-valid flag after joining.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
