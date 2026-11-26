use std::io::{self, Read, Write};

pub fn csv_step(state: u8, byte: u8) -> Option<(u8, bool)> {
    match state {
        0 => {
            // FIELD_START
            if byte == b'"' {
                Some((2, false))
            } else if byte == b',' {
                Some((0, true))
            } else {
                Some((1, false))
            }
        }
        1 => {
            // UNQUOTED
            if byte == b',' {
                Some((0, true))
            } else if byte == b'"' {
                // Quote in unquoted section: invalid
                None
            } else {
                Some((1, false))
            }
        }
        2 => {
            // QUOTED
            if byte == b'"' {
                Some((3, false))
            } else {
                Some((2, false))
            }
        }
        3 => {
            // AFTER_QUOTE
            if byte == b'"' {
                // Doubled quote: stay in quoted state
                Some((2, false))
            } else if byte == b',' {
                Some((0, true))
            } else {
                // Other byte in AFTER_QUOTE: invalid
                None
            }
        }
        _ => {
            // Invalid state
            None
        }
    }
}

fn main() {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut buf = [0u8; 1];
    
    let mut state: u8 = 0; // FIELD_START
    let mut fields: u64 = 1;
    let mut bytes_read: u64 = 0;
    let mut eof_reached = false;
    let mut read_error = false;

    loop {
        match reader.read(&mut buf) {
            Ok(0) => {
                eof_reached = true;
                break;
            }
            Ok(1) => {
                let b = buf[0];
                bytes_read += 1;
                
                if bytes_read > 1024 {
                    let mut out = io::stdout();
                    let _ = out.write_all(b"invalid\n");
                    let _ = out.flush();
                    return;
                }
                
                if b == b'\n' {
                    break;
                }
                
                match csv_step(state, b) {
                    Some((next_state, separates)) => {
                        state = next_state;
                        if separates {
                            fields += 1;
                        }
                    }
                    None => {
                        let mut out = io::stdout();
                        let _ = out.write_all(b"invalid\n");
                        let _ = out.flush();
                        return;
                    }
                }
            }
            Ok(_) => {
                // Should not happen with 1-byte buffer
                read_error = true;
                break;
            }
            Err(_) => {
                read_error = true;
                break;
            }
        }
    }

    if read_error {
        let mut err = io::stderr();
        let _ = err.write_all(b"read failed\n");
        let _ = err.flush();
        std::process::exit(1);
    }

    // Check for invalid final states
    if state == 2 || (eof_reached && bytes_read == 0) {
        let mut out = io::stdout();
        let _ = out.write_all(b"invalid\n");
        let _ = out.flush();
        return;
    }

    let mut out = io::stdout();
    let _ = out.write_all(format!("{}\n", fields).as_bytes());
    let _ = out.flush();
}
