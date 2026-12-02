use std::env;
use std::io::{self, Write};

pub fn uaf_closed_session(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 || mode > 1 {
        return None;
    }
    
    match mode {
        0 => {
            // Mode 0: return twice the input plus 1
            Some(value * 2 + 1)
        },
        1 => {
            // Mode 1: closed session, return None (repaired behavior)
            None
        },
        _ => None,
    }
}

fn parse_int(text: &str, min: i32, max: i32) -> Option<i32> {
    // Check if the string is empty
    if text.is_empty() {
        return None;
    }
    
    // Use i32::from_str_radix to handle signed integers
    match text.parse::<i32>() {
        Ok(value) => {
            // Check if value is within range
            if value >= min && value <= max {
                Some(value)
            } else {
                None
            }
        },
        Err(_) => {
            // Parsing failed (invalid format, overflow, etc.)
            None
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check if we have exactly 3 arguments (program name + 2 values)
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the first argument as value
    let value = match parse_int(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Parse the second argument as mode
    let mode = match parse_int(&args[2], 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Call the function
    let result = uaf_closed_session(value, mode);
    
    // Output the result
    match result {
        Some(n) => println!("{}", n),
        None => println!("invalid"),
    }
}
