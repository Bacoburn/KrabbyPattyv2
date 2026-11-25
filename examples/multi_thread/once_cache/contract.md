# Once-initialized cache

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Have two workers lazily initialize a shared cache to five plus input squared.
Use a shared Mutex containing the optional value and initialization count so
one worker initializes it. Join both workers and return both observed values
and the number of initializations.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
