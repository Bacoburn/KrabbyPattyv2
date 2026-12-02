use std::env;
use std::io::{self, Write};

pub fn null_string_argument(value: i32, mode: u8) -> Option<i32> {
    // Reject values outside -99..=99
    if value < -99 || value > 99 {
        return None;
    }
    
    // Reject modes other than 0 or 1
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 returns None (repaired undefined behavior)
    if mode == 1 {
        return None;
    }
    
    // Mode 0: compute based on value
    // If value < 0, string becomes "eading" (length 6)
    // Otherwise, string is "reading" (length 7)
    Some(7 - i32::from(value < 0))
}

fn parse_arg(text: &str, min: i32, max: i32) -> Option<i32> {
    // Parse the integer
    let value = text.parse::<i32>().ok()?;
    
    // Check if it's within bounds
    if value < min || value > max {
        return None;
    }
    
    Some(value)
}

fn parse_mode(text: &str) -> Option<u8> {
    // Parse the mode as u8
    let mode = text.parse::<u8>().ok()?;
    
    // Check if it's within bounds (0 or 1)
    if mode > 1 {
        return None;
    }
    
    Some(mode)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check for exactly 3 arguments (program name + 2 values)
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the value and mode
    let value = parse_arg(&args[1], -99, 99);
    let mode = parse_mode(&args[2]);
    
    // If either parsing failed, print invalid
    let (value, mode) = match (value, mode) {
        (Some(v), Some(m)) => (v, m),
        _ => {
            println!("invalid");
            return;
        }
    };
    
    // Call the helper function
    let result = null_string_argument(value, mode);
    
    // Print the result or "invalid"
    match result {
        Some(val) => println!("{}", val),
        None => println!("invalid"),
    }
}
