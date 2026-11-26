Rust interface
The contract exposes `pub fn apply_transform(command: &str, value: i32) -> Option<i64>`. The standalone program invokes this after parsing CLI arguments. It maps "scale" to multiplication by 2 and "clamp" to range limiting [0, 100]. Invalid commands yield `None`.

Observable behavior
Input is parsed from command-line arguments (implied by "CLI details"). For valid "scale" or "clamp" commands, stdout prints the integer result followed by a newline. Exit status is 0 for success and invalid inputs. For invalid input (unrecognized command or parse failure), stdout prints "invalid\n". The C code explicitly returns 0 in error cases, implying no non-zero exit status is generated for logic errors, only successful termination.

Implementation
The C `scale` callback multiplies by 2 using a context struct; the Rust implementation uses direct arithmetic `(value as i64) * 2`. The C `clamp` callback uses min/max checks against static config structs; the Rust implementation uses `max(0, value.min(100))`. The function handles memory manually in C; Rust manages data safely via stack allocation and immutable references. No concurrency or worker threads are present.

Boundary cases
Key cases include `i32::MAX` for "scale", causing overflow if not cast to `i64` before multiplication. The contract ensures return type is `i64`, preventing wrap-around. Empty strings or non-integer inputs result in `None` or "invalid" output per parsing logic. Values outside [0, 100] for "clamp" are correctly bounded. Truncated inputs are handled by the parser's validation.
