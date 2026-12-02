use std::env;
use std::io::{self, Write};

pub fn fmt_long_decimal(value: i32, mode: u8) -> Option<i64> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Calculate and return the result
    const BASE: i64 = 3_000_000_000;
    Some(BASE + i64::from(value))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value argument
    let value_str = &args[1];
    let value = parse_arg(value_str, -99, 99);
    if value.is_none() {
        println!("invalid");
        return;
    }
    let value = value.unwrap();
    
    // Parse mode argument
    let mode_str = &args[2];
    let mode = parse_arg(mode_str, 0, 1);
    if mode.is_none() {
        println!("invalid");
        return;
    }
    let mode = mode.unwrap() as u8;
    
    // Call the helper function
    match fmt_long_decimal(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}

fn parse_arg(text: &str, minimum: i32, maximum: i32) -> Option<i32> {
    // Check if first character is valid
    if text.is_empty() || 
       (!text.starts_with('+') && !text.starts_with('-') && 
        !text.chars().next().map_or(false, |c| c.is_ascii_digit())) {
        return None;
    }
    
    // Parse the integer
    let parsed = text.parse::<i32>();
    if let Ok(value) = parsed {
        // Check range
        if value >= minimum && value <= maximum {
            Some(value)
        } else {
            None
        }
    } else {
        // Parsing failed (e.g., non-numeric characters)
        None
    }
}
