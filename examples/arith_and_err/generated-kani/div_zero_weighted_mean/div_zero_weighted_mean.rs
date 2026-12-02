use std::env;
use std::io::{self, Write};

pub fn div_zero_weighted_mean(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 path: returns None as per contract (repairing undefined behavior)
    if mode == 1 {
        return None;
    }
    
    // Mode 0 path: compute (4 * value + 1) / 3
    let numerator = 4 * value + 1;
    Some(numerator / 3)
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
    match div_zero_weighted_mean(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("division error"),
    }
}
