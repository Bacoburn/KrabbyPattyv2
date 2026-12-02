use std::env;
use std::io::{self, Write};

pub fn conv_signed_comparison(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0: Compare absolute value to 10
    if mode == 0 {
        let abs_value = value.abs();
        Some(if abs_value < 10 { 1 } else { 0 })
    } else {
        // Mode 1: Always return 1 (as described in the contract)
        Some(1)
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check value range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check mode range
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Call the helper function
    match conv_signed_comparison(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid conversion"),
    }
}
