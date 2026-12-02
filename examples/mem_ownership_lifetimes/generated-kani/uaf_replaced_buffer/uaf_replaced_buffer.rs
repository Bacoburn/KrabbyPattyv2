#![forbid(unsafe_code)]

use std::env;
use std::process::exit;

pub fn uaf_replaced_buffer(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    if mode > 1 {
        return None;
    }
    
    // Both modes return the second element of the buffer, which is value + 4
    Some(value + 4)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check for exactly two arguments (excluding program name)
    if args.len() != 3 {
        println!("invalid");
        exit(0);
    }
    
    // Parse the value
    let value_str = &args[1];
    let value: i32 = match value_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            exit(0);
        }
    };
    
    // Check if value is within range [-99, 99]
    if value < -99 || value > 99 {
        println!("invalid");
        exit(0);
    }
    
    // Parse the mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            exit(0);
        }
    };
    
    // Check if mode is within range [0, 1]
    if mode > 1 {
        println!("invalid");
        exit(0);
    }
    
    // Compute the result
    let result = uaf_replaced_buffer(value, mode);
    
    // Output the result
    match result {
        Some(val) => println!("{}", val),
        None => println!("invalid"),
    }
}
