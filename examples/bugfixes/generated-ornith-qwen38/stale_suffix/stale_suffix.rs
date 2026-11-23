use std::io::{self, BufRead, Write};

fn main() {
    let stdin = io::stdin();
    let mut line = String::new();

    match stdin.read_line(&mut line) {
        Ok(0) => {
            // EOF with no data
            eprintln!("invalid");
            return;
        }
        Ok(_) => {}
        Err(_) => {
            eprintln!("invalid");
            return;
        }
    }

    // Strip trailing \r\n or \n
    let trimmed = line
        .trim_end_matches(['\n', '\r'])
        .trim_end_matches(['\r', '\n']);

    // Get the byte length
    let byte_len = trimmed.len();

    if byte_len >= 8 {
        eprintln!("invalid");
        return;
    }

    // Print the trimmed string (which is at most 7 bytes)
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle
        .write_all(trimmed.as_bytes())
        .and_then(|_| handle.write_all(b"\n"))
        .ok();
}
