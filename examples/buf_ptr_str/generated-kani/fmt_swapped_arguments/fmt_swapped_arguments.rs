use std::env;
use std::io::{self, Write};

pub fn fmt_swapped_arguments(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Both modes return the same result: value + 9
    Some(value + 9)
}

fn parse_i32(text: &str, min: i32, max: i32) -> Option<i32> {
    // Check if string is empty or only contains sign
    if text.is_empty() || (text.len() == 1 && (text == "+" || text == "-")) {
        return None;
    }
    
    // Check first character
    let first_char = text.chars().next().unwrap();
    if first_char != '+' && first_char != '-' && (first_char < '0' || first_char > '9') {
        return None;
    }
    
    // Parse the number
    let parsed: i64 = match text.parse() {
        Ok(val) => val,
        Err(_) => return None,
    };
    
    // Check if it's within range
    if parsed < min as i64 || parsed > max as i64 {
        return None;
    }
    
    Some(parsed as i32)
}

fn parse_u8(text: &str, min: u8, max: u8) -> Option<u8> {
    // Check if string is empty
    if text.is_empty() {
        return None;
    }
    
    // Check first character
    let first_char = text.chars().next().unwrap();
    if first_char != '+' && first_char != '-' && (first_char < '0' || first_char > '9') {
        return None;
    }
    
    // Parse the number
    let parsed: i64 = match text.parse() {
        Ok(val) => val,
        Err(_) => return None,
    };
    
    // Check if it's within range
    if parsed < min as i64 || parsed > max as i64 {
        return None;
    }
    
    Some(parsed as u8)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        writeln!(io::stdout(), "invalid").unwrap();
        return;
    }
    
    // Parse value
    let value = match parse_i32(&args[1], -99, 99) {
        Some(val) => val,
        None => {
            writeln!(io::stdout(), "invalid").unwrap();
            return;
        }
    };
    
    // Parse mode
    let mode = match parse_u8(&args[2], 0, 1) {
        Some(m) => m,
        None => {
            writeln!(io::stdout(), "invalid").unwrap();
            return;
        }
    };
    
    // Call helper function
    match fmt_swapped_arguments(value, mode) {
        Some(result) => {
            writeln!(io::stdout(), "count:{}", result).unwrap();
        }
        None => {
            writeln!(io::stdout(), "invalid").unwrap();
        }
    }
}
