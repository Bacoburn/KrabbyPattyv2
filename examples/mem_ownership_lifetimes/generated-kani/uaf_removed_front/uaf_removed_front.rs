use std::env;
use std::io::{self, Write};

pub fn uaf_removed_front(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 || mode > 1 {
        return None;
    }
    
    // Both modes return the removed front item's value, which is the input minus 1
    Some(value - 1)
}

fn parse_strict_int(s: &str, min: i64, max: i64) -> Option<i64> {
    // Check if the string is empty or starts with an invalid character
    if s.is_empty() || 
       !(s.starts_with('+') || s.starts_with('-') || ('0'..='9').contains(&s.chars().next().unwrap())) {
        return None;
    }
    
    // Parse the integer
    let parsed = s.parse::<i64>();
    
    match parsed {
        Ok(value) => {
            // Check if the entire string was consumed (no trailing characters)
            // This is implicitly handled by str::parse which only consumes valid digits
            // However, we need to ensure that parsing consumed the entire string
            // We can do this by checking if the string matches exactly what we parsed
            let parsed_str = value.to_string();
            let negated_str = format!("-{}", value.abs());
            
            // If it's negative and starts with "-", we check for exact match
            // If it's positive, we check for exact match
            if s == parsed_str || (value >= 0 && s == parsed_str) || 
               (value < 0 && s == negated_str) {
                // Check bounds
                if value >= min && value <= max {
                    Some(value)
                } else {
                    None
                }
            } else {
                // The parse consumed only part of the string, which means there were trailing characters
                None
            }
        },
        Err(_) => None,
    }
}

fn print_invalid() {
    println!("invalid");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check number of arguments
    if args.len() != 3 {
        print_invalid();
        return;
    }
    
    // Parse the first argument (value)
    let value_long = match parse_strict_int(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            print_invalid();
            return;
        }
    };
    
    // Parse the second argument (mode)
    let mode_long = match parse_strict_int(&args[2], 0, 1) {
        Some(v) => v,
        None => {
            print_invalid();
            return;
        }
    };
    
    // Convert to appropriate types
    let value: i32 = value_long as i32;
    let mode: u8 = mode_long as u8;
    
    // Call the function
    match uaf_removed_front(value, mode) {
        Some(result) => println!("{}", result),
        None => print_invalid(),
    }
}
