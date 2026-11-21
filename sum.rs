use std::io::{self, Write};

fn main() {
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(n) if n > 0 => {}
        _ => {
            eprint!("expected two integers\n");
            std::process::exit(2);
        }
    }

    let parts: Vec<&str> = input.trim().split_whitespace().collect();
    if parts.len() != 2 {
        eprint!("expected two integers\n");
        std::process::exit(2);
    }

    let left: i32 = match parts[0].parse() {
        Ok(n) => n,
        Err(_) => {
            eprint!("expected two integers\n");
            std::process::exit(2);
        }
    };

    let right: i32 = match parts[1].parse() {
        Ok(n) => n,
        Err(_) => {
            eprint!("expected two integers\n");
            std::process::exit(2);
        }
    };

    let sum: i64 = left as i64 + right as i64;
    println!("{}", sum);
}
