use std::env;
use std::process::exit;

pub fn null_callback(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0: perform the transformation
    if mode == 0 {
        Some(2 * value + 1)
    } else {
        // Mode 1: no transformation, return None
        None
    }
}

fn parse_arg(text: &str, minimum: i32, maximum: i32) -> Option<i32> {
    // Try to parse the string as an integer
    match text.parse::<i32>() {
        Ok(value) => {
            // Check if value is within range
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
    
    // Check number of arguments
    if args.len() != 3 {
        println!("invalid");
        exit(0);
    }
    
    // Parse the value argument
    let value = match parse_arg(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            exit(0);
        }
    };
    
    // Parse the mode argument
    let mode = match parse_arg(&args[2], 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            exit(0);
        }
    };
    
    // Call the callback function
    match null_callback(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
