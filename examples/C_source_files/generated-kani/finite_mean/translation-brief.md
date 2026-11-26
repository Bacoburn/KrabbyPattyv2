Rust interface
`pub fn valid_sample(value: f64) -> bool`. Called in the standalone program during argument parsing, prior to accumulating the value into the running mean. No concurrent workers exist; execution is single-threaded sequential processing of `args[1..]`.

Observable behavior
Consumes command-line arguments (strings). For zero arguments beyond the binary name: prints "invalid\n" to stdout and exits 0. For any argument failing parsing, being non-finite, or exceeding magnitude 1e100: prints "invalid\n" to stdout and exits 0 on first error. For valid inputs: computes mean, prints it formatted to three decimal places followed by a newline (e.g., "3.500\n") to stdout, then exits 0. No stderr usage specified for normal operation or invalid input handling per the C logic.

Implementation
Map `strtod` parsing to Rust’s `str::parse::<f64>()`, checking for parse errors. Use `valid_sample` to check `is_finite()` and magnitude constraints (`value.abs() <= 1e100`). Implement the online mean algorithm using `mean += (value - mean) / count as f64` within a sequential iterator loop over argument slices. No explicit synchronization or multi-threading is required.

Boundary cases
Empty argument list (argc < 2) triggers "invalid". Trailing non-numeric characters in arguments cause rejection. Values exactly at 1e100 are valid; values above 1e100 are rejected. Infinity or NaN inputs are rejected via `valid_sample`. Overflow during addition is implicitly handled by the Kahan-style update logic, but Rust’s IEEE 754 semantics handle overflows as infinity, which subsequent checks would reject if it occurred before final output (though mathematically stable for mean).
