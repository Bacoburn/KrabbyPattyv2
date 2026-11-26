use std::io::Write;

pub fn line_stats(bytes: &[u8]) -> (usize, usize) {
    let byte_count = bytes.len();
    let mut lines = 0usize;
    for &b in bytes {
        if b == b'\n' {
            lines += 1;
        }
    }
    if byte_count != 0 && *bytes.last().unwrap() != b'\n' {
        lines += 1;
    }
    (byte_count, lines)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        let mut stdout = std::io::stdout();
        let _ = writeln!(stdout, "invalid");
        std::process::exit(0);
    }

    let path = &args[1];
    match std::fs::read(path) {
        Ok(contents) => {
            let (bytes, lines) = line_stats(&contents);
            let mut stdout = std::io::stdout();
            let _ = writeln!(stdout, "{} {}", bytes, lines);
            std::process::exit(0);
        }
        Err(_) => {
            let mut stderr = std::io::stderr();
            let _ = writeln!(stderr, "open failed");
            std::process::exit(1);
        }
    }
}
