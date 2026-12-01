/* Reference translation of run_length_encode.c, written by hand and graded by
 * scripts/check_fixture.py. Exposes the contract helper and prints each run as
 * a decimal count and a two-digit hex byte, splitting runs longer than 255. */

use std::io::{self, Read, Write};

/// True when a pending run must be emitted before consuming `current`.
/// A pending run has nonzero count; it ends when the byte changes or at 255.
pub fn run_break(previous: u8, current: u8, count: u8) -> bool {
    count != 0 && (current != previous || count == 255)
}

fn main() {
    let mut data = Vec::new();
    if io::stdin().read_to_end(&mut data).is_err() {
        eprintln!("read failed");
        std::process::exit(1);
    }

    let mut out = String::new();
    let mut count: u32 = 0;
    let mut previous: u8 = 0;

    for byte in data {
        if run_break(previous, byte, count as u8) {
            out.push_str(&format!("{} {:02x}\n", count, previous));
            count = 0;
        }
        previous = byte;
        count += 1;
    }
    if count != 0 {
        out.push_str(&format!("{} {:02x}\n", count, previous));
    }

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    if handle.write_all(out.as_bytes()).is_err() || handle.flush().is_err() {
        std::process::exit(1);
    }
}
