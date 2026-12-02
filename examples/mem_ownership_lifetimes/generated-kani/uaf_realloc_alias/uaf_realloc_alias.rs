use std::env;
use std::io::{self, Write};

pub fn uaf_realloc_alias(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Both modes return the same result: value + 7
    Some(value + 7)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check number of arguments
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
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate ranges
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Call the function
    match uaf_realloc_alias(value, mode) {
        Some(result) => {
            println!("{}", result);
        }
        None => {
            println!("invalid");
        }
    }
}
