use std::io::{self, Write};

/// Apply a configured transform to an integer value.
///
/// - "scale": returns `Some(value as i64 * 2)`
/// - "clamp": returns `Some(value.clamp(0, 100) as i64)`
/// - any other command: returns `None`
pub fn apply_transform(command: &str, value: i32) -> Option<i64> {
    match command {
        "scale" => Some((value as i64) * 2),
        "clamp" => {
            let v = (value as i64).clamp(0, 100);
            Some(v)
        }
        _ => None,
    }
}

fn main() {
    let mut input = String::new();
    if let Ok(_) = io::stdin().read_line(&mut input) {
        let input = input.trim_end();
        let mut parts = input.split_whitespace();
        let command = parts.next();
        let value_str = parts.next();

        if let (Some(cmd), Some(val)) = (command, value_str) {
            if let Ok(value) = val.parse::<i32>() {
                match apply_transform(cmd, value) {
                    Some(result) => {
                        let mut stdout = io::stdout();
                        let _ = writeln!(stdout, "{}", result);
                        let _ = stdout.flush();
                        return;
                    }
                    None => {
                        let mut stdout = io::stdout();
                        let _ = writeln!(stdout, "invalid");
                        let _ = stdout.flush();
                        return;
                    }
                }
            }
        }
    }

    let mut stdout = io::stdout();
    let _ = writeln!(stdout, "invalid");
    let _ = stdout.flush();
}
