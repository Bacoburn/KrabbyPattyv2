fn main() {
    use std::io::{self, Write};

    let mut input = String::new();
    let stdin = io::stdin();
    if let Err(_) = stdin.read_line(&mut input) {
        let stdout = io::stdout();
        let mut lock = stdout.lock();
        let _ = writeln!(lock, "invalid");
        return;
    }

    let tokens: Vec<&str> = input.split_whitespace().collect();
    if tokens.len() < 2 {
        let stdout = io::stdout();
        let mut lock = stdout.lock();
        let _ = writeln!(lock, "invalid");
        return;
    }

    let first: Option<i64> = tokens[0].parse().ok();
    let second: Option<i64> = tokens[1].parse().ok();

    match (first, second) {
        (Some(a), Some(b)) if a >= -1_000_000_000 && a <= 1_000_000_000 && b >= -1_000_000_000 && b <= 1_000_000_000 => {
            let stdout = io::stdout();
            let mut lock = stdout.lock();
            let _ = writeln!(lock, "{} {}", a, b);
        }
        _ => {
            let stdout = io::stdout();
            let mut lock = stdout.lock();
            let _ = writeln!(lock, "invalid");
        }
    }
}
