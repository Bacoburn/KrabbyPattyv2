use std::io::{self, Write};

pub fn ovf_abs_coordinate(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if !(-99..=99).contains(&value) {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 returns None (repair for undefined behavior)
    if mode == 1 {
        return None;
    }
    
    // Mode 0: compute absolute value
    value.checked_abs()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    let value_str = &args[1];
    let mode_str = &args[2];
    
    // Parse value
    let value = match parse_int(value_str, -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Parse mode
    let mode = match parse_int(mode_str, 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Call the helper function
    match ovf_abs_coordinate(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("overflow"),
    }
}

fn parse_int(text: &str, min: i32, max: i32) -> Option<i32> {
    if text.is_empty() {
        return None;
    }
    
    // Check for valid syntax (optional sign followed by digits)
    let mut chars = text.chars().peekable();
    let start_char = chars.next().unwrap();
    
    // Must be a digit, or a sign followed by a digit
    if start_char != '+' && start_char != '-' {
        if !start_char.is_ascii_digit() {
            return None;
        }
    } else {
        // If we have a sign, next char must be a digit
        if let Some(next) = chars.peek() {
            if !next.is_ascii_digit() {
                return None;
            }
        } else {
            // Sign without following digit
            return None;
        }
    }
    
    // Try to parse the integer
    match text.parse::<i32>() {
        Ok(value) => {
            // Check if it's in range
            if value >= min && value <= max {
                Some(value)
            } else {
                None
            }
        }
        Err(_) => None,
    }
}
