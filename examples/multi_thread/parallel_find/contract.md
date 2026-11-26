# Parallel first match

Expose compute(input: u8) -> Vec<i64>. Accept input 0 through 8 in the CLI.
Worker zero searches even indices and worker one searches odd indices below
input. The matching indices have remainder one modulo three. Publish the
smallest match in a shared mutex-protected value and return it after joining.
Return minus one if nothing matches.

Spawn all 2 workers for each valid input, including zero. The harness checks
the returned values under the selected scheduler.
