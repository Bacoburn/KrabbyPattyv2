use std::env;
use std::process;

pub fn null_payload_length(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0: compute 2 * value + 1
    if mode == 0 {
        let result = 2_i32.wrapping_mul(value).wrapping_add(1);
        Some(result)
    } else {
        // Mode 1: return None to avoid undefined behavior (null pointer dereference)
        None
    }
}

fn parse_i32(text: &str, min: i32, max: i32) -> Option<i32> {
    // Check if string is empty
    if text.is_empty() {
        return None;
    }
    
    // Parse the integer
    match text.parse::<i32>() {
        Ok(value) => {
            // Check bounds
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
        process::exit(0);
    }
    
    // Parse value
    let value = match parse_i32(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Parse mode
    let mode_val = match parse_i32(&args[2], 0, 1) {
        Some(v) => v,
        None => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    let mode = mode_val as u8;
    
    // Compute result
    match null_payload_length(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
