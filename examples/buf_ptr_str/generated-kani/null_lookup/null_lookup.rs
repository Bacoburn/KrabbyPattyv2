use std::env;

#[derive(Clone, Copy)]
struct Record {
    score: i32,
}

pub fn null_lookup(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 represents a missing record and should return None
    if mode == 1 {
        return None;
    }
    
    // Mode 0: return the score value (value + 6)
    let entry = Record { score: value + 6 };
    Some(entry.score)
}

fn parse_int(s: &str, min: i32, max: i32) -> Option<i32> {
    // Check if string is empty
    if s.is_empty() {
        return None;
    }
    
    // Check first character
    let first = s.chars().next().unwrap();
    if !(first == '+' || first == '-' || ('0'..='9').contains(&first)) {
        return None;
    }
    
    // Parse the integer
    match s.parse::<i32>() {
        Ok(val) if val >= min && val <= max => Some(val),
        _ => None,
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value = match parse_int(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Parse mode
    let mode = match parse_int(&args[2], 0, 1) {
        Some(v) => v as u8,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Call the lookup function
    match null_lookup(value, mode) {
        Some(score) => println!("{}", score),
        None => println!("invalid"),
    }
}
