use std::io::{self, Write};

fn main() {
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(_) => {}
        Err(_) => {
            let mut stderr = io::stderr();
            let _ = write!(stderr, "error: failed to read input\n");
            std::process::exit(1);
        }
    }

    let input = input.trim();

    // Split by whitespace
    let parts: Vec<&str> = input.split_whitespace().collect();

    if parts.len() != 2 {
        println!("invalid");
        return;
    }

    let parse_bound = 1_000_000_000i64;

    let payload: i64 = match parts[0].parse::<i64>() {
        Ok(v) if v >= -parse_bound && v <= parse_bound => v,
        _ => {
            println!("invalid");
            return;
        }
    };

    let capacity: i64 = match parts[1].parse::<i64>() {
        Ok(v) if v >= -parse_bound && v <= parse_bound => v,
        _ => {
            println!("invalid");
            return;
        }
    };

    if payload < 0 || capacity < 0 {
        println!("invalid");
        return;
    }

    // The correct condition: payload + 2 <= capacity
    if payload + 2 <= capacity {
        println!("fits");
    } else {
        println!("too large");
    }
}
