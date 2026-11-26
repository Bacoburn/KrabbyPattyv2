use std::io::{self, Read, Write};

pub fn run_break(previous: u8, current: u8, count: u8) -> bool {
    if count != 0 && (current != previous || count == 255) {
        true
    } else {
        false
    }
}

fn main() {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut buf = [0u8; 4096];
    let mut out = io::stdout();
    let mut out = out.lock();

    let mut has_previous = false;
    let mut previous: u8 = 0;
    let mut count: u8 = 0;

    let mut read_failed = false;
    let mut write_failed = false;

    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                for &b in &buf[..n] {
                    if has_previous {
                        if run_break(previous, b, count) {
                            // Emit the pending run
                            if let Err(_) = writeln!(out, "{} {:02x}", count, previous) {
                                eprintln!("write failed");
                                write_failed = true;
                                break;
                            }
                            count = 0;
                        }
                    }
                    previous = b;
                    count += 1;
                    if count == 255 {
                        // Force flush at 255
                        if let Err(_) = writeln!(out, "{} {:02x}", count, previous) {
                            eprintln!("write failed");
                            write_failed = true;
                            break;
                        }
                        count = 0;
                    }
                    has_previous = true;
                }
                if write_failed {
                    break;
                }
            }
            Err(_) => {
                read_failed = true;
                break;
            }
        }
    }

    if write_failed {
        std::process::exit(1);
    }

    if read_failed {
        eprintln!("read failed");
        std::process::exit(1);
    }

    // Flush any remaining pending run
    if count != 0 {
        if let Err(_) = writeln!(out, "{} {:02x}", count, previous) {
            eprintln!("write failed");
            std::process::exit(1);
        }
    }

    if let Err(_) = out.flush() {
        eprintln!("write failed");
        std::process::exit(1);
    }
}
