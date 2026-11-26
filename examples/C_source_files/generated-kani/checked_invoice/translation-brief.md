Rust interface
The standalone program invokes `invoice_total(quantity: u64, unit_cents: u64) -> Option<u64>`. This function must be called with parsed arguments from the CLI. The main function calls this helper to obtain the total cents, handling the `Option` return value before formatting.

Observable behavior
Input requires exactly two command-line arguments representing non-negative integers. Valid inputs produce stdout output in `dollars.cents` format (e.g., "123.45\n"), where the integer part is quantity * unit_cents / 100 and the fractional part is zero-padded to two digits. Exit status is 0 for success. Invalid inputs (wrong argument count, non-numeric strings, trailing garbage) result in stdout "invalid" and exit status 0. Multiplication overflow results in stdout "overflow" and exit status 0. No stderr output is expected in any scenario.

Implementation
The C `parse_amount` logic maps to Rust’s `u64::from_str_radix` or manual parsing, checking for parse errors. The overflow check `quantity > ULLONG_MAX / unit_cents` translates to using `quantity.checked_mul(unit_cents)`. This method returns `None` on overflow and `Some(product)` otherwise, directly mapping to the required `Option<u64>` return type. For formatting, use integer division and modulo operations. No concurrency is involved; execution is sequential single-threaded. The Rust program should parse CLI args, call `invoice_total`, and print the result using formatted string macros.

Boundary cases
Zero quantity or unit price must yield "0.00". Maximum `u64` inputs causing overflow must return `None`, triggering the "overflow" message. Input with leading zeros is valid (e.g., "01"). Negative numbers or non-digit characters cause rejection ("invalid"). Large numbers requiring more than 19 digits fail parsing. The boundary between valid and invalid output hinges on exact string termination after number parsing in the original C, which Rust's `parse` handles strictly by default.
