use std::io::Write;
use std::io::{self, BufRead};

/// Parse a line (with LF removed) expecting the format `tag=VALUE`.
/// Returns Some(value) where value is 1..=16 printable ASCII bytes (32..=126),
/// or None for invalid input.
pub fn parse_tag(line: &[u8]) -> Option<Vec<u8>> {
    // The line must start with "tag=" (4 bytes) followed by 1 to 16 printable ASCII bytes.
    // So total length must be in [5, 20].
    if line.len() < 5 || line.len() > 20 {
        return None;
    }
    // Check prefix "tag="
    if &line[..4] != b"tag=" {
        return None;
    }
    // Check that all bytes in the value portion (line[4..]) are printable ASCII (32..=126)
    for &b in &line[4..] {
        if b < 32 || b > 126 {
            return None;
        }
    }
    // Return an owned copy of the value
    Some(Vec::from(&line[4..]))
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock();
    let mut line = String::new();

    // Read the first line from stdin
    let bytes_read = lines.read_line(&mut line).unwrap_or(0);

    if bytes_read == 0 {
        // EOF before any data
        println!("invalid");
        return;
    }

    // Strip trailing newline if present
    let line_bytes: &[u8] = if line.ends_with('\n') {
        &line.as_bytes()[..line.len() - 1]
    } else {
        line.as_bytes()
    };

    match parse_tag(line_bytes) {
        Some(value) => {
            // Print the value followed by a newline
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            let _ = handle.write_all(&value);
            let _ = handle.write_all(b"\n");
        }
        None => {
            println!("invalid");
        }
    }
}
