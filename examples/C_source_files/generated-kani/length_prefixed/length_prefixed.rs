use std::io::{self, Read, Write};

pub fn frame_stats(input: &[u8]) -> Option<(usize, u32)> {
    if input.is_empty() {
        return None;
    }

    let length_byte = input[0];
    let length = length_byte as usize;

    if length > 8 {
        return None;
    }

    // Need at least 1 byte for length + 'length' bytes for payload
    if input.len() < 1 + length {
        return None;
    }

    let payload = &input[1..1 + length];
    let total: u32 = payload.iter().map(|b| *b as u32).sum();

    Some((length, total))
}

fn main() {
    let mut buffer = Vec::new();
    let mut stdin = io::stdin();

    if let Err(e) = stdin.read_to_end(&mut buffer) {
        eprintln!("{}", e);
        std::process::exit(1);
    }

    match frame_stats(&buffer) {
        Some((length, total)) => {
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            let _ = writeln!(handle, "{} {}", length, total);
        }
        None => {
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            let _ = writeln!(handle, "invalid");
        }
    }
}
