use std::env;
use std::io::{self, Write};

pub fn oob_record_stride(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0 returns Some(30) as specified in the contract
    if mode == 0 {
        return Some(30);
    }
    
    // Mode 1 intentionally causes out-of-bounds access in C,
    // but we return None as per the contract's repaired behavior
    None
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
        Ok(m) if m <= 1 => m,
        _ => {
            println!("invalid");
            return;
        }
    };
    
    // Call the helper function
    match oob_record_stride(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
