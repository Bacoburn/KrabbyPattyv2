use std::io::{self, Read, Write};

pub fn decode_header(bytes: &[u8]) -> Option<(u16, u32)> {
    if bytes.len() < 6 {
        return None;
    }
    let category = u16::from_be_bytes([bytes[0], bytes[1]]);
    let sequence = u32::from_le_bytes([bytes[2], bytes[3], bytes[4], bytes[5]]);
    Some((category, sequence))
}

fn main() {
    let mut input = io::stdin();
    let mut buffer = [0u8; 6];

    match input.read_exact(&mut buffer) {
        Ok(()) => {
            match decode_header(&buffer) {
                Some((category, sequence)) => {
                    let stdout = io::stdout();
                    let mut handle = stdout.lock();
                    let _ = writeln!(handle, "{} {}", category, sequence);
                }
                None => {
                    // This shouldn't happen since we checked length, but handle it
                    let stdout = io::stdout();
                    let mut handle = stdout.lock();
                    let _ = writeln!(handle, "invalid");
                }
            }
        }
        Err(e) => {
            if e.kind() == io::ErrorKind::UnexpectedEof {
                // Short read / EOF: print "invalid" to stdout, exit 0
                let stdout = io::stdout();
                let mut handle = stdout.lock();
                let _ = writeln!(handle, "invalid");
            } else {
                // I/O error: print "read failed" to stderr, exit 1
                let stderr = io::stderr();
                let mut handle = stderr.lock();
                let _ = writeln!(handle, "read failed");
                std::process::exit(1);
            }
        }
    }
}
