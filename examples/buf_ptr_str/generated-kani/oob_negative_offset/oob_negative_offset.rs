use std::env;
use std::io::{self, Write};

pub fn oob_negative_offset(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0 returns value + 2, Mode 1 returns None (repairing UB)
    match mode {
        0 => Some(value + 2),
        _ => None, // This is unreachable due to above check, but included for clarity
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
    let value = match args[1].parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate value range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse mode
    let mode = match args[2].parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate mode range
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Compute result
    match oob_negative_offset(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
