use std::env;
use std::io::{self, Write};

pub fn null_allocation_failure(value: i32, mode: u8) -> Option<i32> {
    // Contract-required guards for verifier safety
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    // Model allocation failure for mode 1
    if mode == 1 {
        // In C: malloc returns NULL. We don't write to it.
        // Rust equivalent: Return None immediately.
        return None;
    }

    // Mode 0: Valid allocation path
    let result = value - 3;
    Some(result)
}

fn parse_arg(text: &str, minimum: i32, maximum: i32) -> Option<i32> {
    // Check if the string is empty or starts with an invalid character
    if text.is_empty() || 
       (!text.starts_with('+') && !text.starts_with('-') && 
        (!text.chars().next().unwrap().is_ascii_digit())) {
        return None;
    }

    // Parse the integer
    match text.parse::<i32>() {
        Ok(value) => {
            if value >= minimum && value <= maximum {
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
    
    // Check for exactly 2 arguments (excluding program name)
    if args.len() != 3 {
        println!("invalid");
        return;
    }

    // Parse the value argument
    let value = match parse_arg(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };

    // Parse the mode argument
    let mode = match parse_arg(&args[2], 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            return;
        }
    };

    // Call the helper function
    let result = null_allocation_failure(value, mode);
    
    match result {
        Some(val) => {
            println!("{}", val);
        }
        None => {
            println!("invalid");
        }
    }
}
