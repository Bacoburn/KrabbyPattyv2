use std::env;
use std::io::{self, Write};

/// Formats a wide-character concept based on value and mode.
/// Returns None if value is out of bounds or mode is invalid.
pub fn fmt_wide_character(value: i32, mode: u8) -> Option<u8> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Compute the result: 'a' + (abs(value) % 26)
    let abs_value = value.abs() as u32;
    let idx = abs_value % 26;
    let result = b'a' + idx as u8;
    
    Some(result)
}

fn parse_int_clamp(s: &str, min: i32, max: i32) -> Option<i32> {
    // Check for empty string
    if s.is_empty() {
        return None;
    }
    
    // Check for whitespace
    if s.chars().any(char::is_whitespace) {
        return None;
    }
    
    // Parse the integer
    let parsed = s.parse::<i32>();
    match parsed {
        Ok(value) => {
            if value >= min && value <= max {
                Some(value)
            } else {
                None
            }
        }
        Err(_) => None,
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check number of arguments
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value and mode
    let value = parse_int_clamp(&args[1], -99, 99);
    let mode = parse_int_clamp(&args[2], 0, 1);
    
    match (value, mode) {
        (Some(v), Some(m)) => {
            // Call the helper function
            if let Some(byte) = fmt_wide_character(v, m as u8) {
                let c = char::from(byte);
                println!("{}", c);
            } else {
                println!("invalid");
            }
        }
        _ => {
            println!("invalid");
        }
    }
}
